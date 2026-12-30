---
id: 12
type: story
title: "The connection list searches the network"
parent: epic-read-only-connection
covers: [E03-REQ-14, E03-REQ-78, E03-REQ-101, E03-REQ-102, E03-REQ-103, E03-REQ-104, E03-REQ-105, E03-REQ-106, E03-REQ-107, E03-REQ-137, E03-REQ-140, E03-REQ-141, E03-REQ-142, E03-REQ-143, E03-REQ-144, E03-REQ-145, E03-REQ-146, E03-REQ-147, E03-REQ-148, E03-REQ-150]
invariants: [INV-1, INV-3, INV-7, INV-8, INV-9]
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/ux-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/mockups/screens.txt, _bmad-output/initiative-rust-port/ux-system-rust-port/DESIGN.md, airos_tui/screens/discovery.py, airos_tui/cli.py, rust/crates/airos-tui-io/src/active.rs, rust/crates/airos-tui-io/src/discovery.rs, tests/compare_journals.py, docs/design.md, airos_tui/device/discovery.py, rust/RULES.md, rust/airos-tui/src/app/section.rs, rust/airos-tui/src/discover.rs, rust/airos-tui/src/lib.rs, rust/airos-tui/src/sections/antennas.rs, rust/airos-tui/src/sections/connect.rs, rust/airos-tui/src/sections/known.rs, rust/airos-tui/src/ui/list.rs, rust/airos-tui/src/ui/notice.rs, rust/airos-tui/src/ui/progress.rs, tests/_apart.py]
after: [11]
refined: true
hitl: false
risk: medium
---

# The connection list searches the network

## Description

The list searches the network, an address or a range, and each address's web, shows what it finds and each device's data, and connects to the one that the user chooses. Its journeys prove the searches against the Python. Story 15's search from this computer uses these searches.

## Requirements

Where it searches:

- **E03-REQ-101 — Searches in place:** The list shall run its searches on a thread of their own, with their progress in place of the found group.
- **E03-REQ-101.1 — The first one:** Before a first search, "Other ways" shall have "Search for antennas on your network (no user or password)" after "Another address…".
- **E03-REQ-101.2 — Its place:** That row shall search at `--target`, else on this computer's networks.
- **E03-REQ-101.3 — An empty address:** WHEN the user accepts the address box empty or blank, the program shall search where that row searches.
- **E03-REQ-104 — Second-level searches:** The list shall offer the search at an address and the active search only after a first search.
- **E03-REQ-104.1 — Their rows:** After it, that row's place shall have "Search again", "Search at an address: …" and "Active search: …", in this order.
- **E03-REQ-104.2 — Again:** "Search again" shall search at the last place searched, the active search's apart.
- **E03-REQ-104.3 — At an address:** "Search at an address: …" shall open a box with the Python's title and text, starting with that same place.
- **E03-REQ-104.4 — The networks:** In that box an empty or blank text shall stand for this computer's networks, as it starts and as it is accepted.
- **E03-REQ-104.5 — Its host:** The program shall search the host of a place typed with a port or as a URL, as the Python.
- **E03-REQ-104.6 — A bad place:** IF the Python's `target_problem` refuses the place typed, THEN the box shall show it again, with the reason beside it.
- **E03-REQ-104.7 — A bad one with no box:** IF it refuses the place of a search with no box, THEN a notice titled "Discovery" shall say that reason.
- **E03-REQ-104.8 — Nothing sent:** A search whose place is refused shall send nothing.
- **E03-REQ-104.19 — Nothing changes:** After a first search, a refused place shall leave what was found and the last place as they were.
- **E03-REQ-104.17 — The first one refused:** WHEN the first search's place is refused, the list shall have E03-REQ-104.1's rows and no group, with that place as the last one.

What a search does:

- **E03-REQ-101.4 — The same requests:** Each search shall send what the Python's sends for the same place and ports (INV-1).
- **E03-REQ-101.5 — A name:** The search's thread shall resolve names, while its progress is in sight and the program takes keys.
- **E03-REQ-101.6 — Its text:** Its progress shall say the Python's "Looking for Ubiquiti antennas on {where} (about {seconds} s)…", and the whole seconds left.
- **E03-REQ-101.19 — Its time:** That search shall take the Python's 3 s, whatever `--timeout` says.
- **E03-REQ-101.7 — In sight:** The whole progress shall be in sight at the three sizes, with ten recent devices too.
- **E03-REQ-14 — One stop per search:** Each search that the interface starts shall end on its own `Stop`, never on `stop_at_ctrl_c`.
- **E03-REQ-102 — Esc stops a search:** WHEN the user presses Esc during a search, the program shall stop it and keep what answered.
- **E03-REQ-102.1 — At once:** The list shall be back 0.5 s after that Esc at most, also while a web or a name does not answer.
- **E03-REQ-102.2 — Nothing after it:** After that Esc, the search shall send no datagram and open no connection.
- **E03-REQ-102.3 — Nobody yet:** IF nothing was found before that Esc, THEN the list shall be as before the search, with its focus, places, ports and rows.
- **E03-REQ-102.4 — A failure:** IF a search fails or panics, THEN the program shall say it in a notice and end that search as Esc does.
- **E03-REQ-103 — Nothing else meanwhile:** WHILE a search runs, the list shall start no other request.
- **E03-REQ-103.1 — Its keys:** WHILE a search runs, only Esc, `?`, `c` and Ctrl+C shall do something.
- **E03-REQ-103.4 — The keys row:** WHILE a search runs, the keys row shall say that Esc stops it.
- **E03-REQ-103.3 — As it ends:** The program shall drop the keys, but for Ctrl+C, pressed before the end of a search was drawn.
- **E03-REQ-103.2 — Leaving:** WHEN the user presses Ctrl+C during a search, the program shall end at once with status 0.

What it found:

- **E03-REQ-101.8 — Another search:** WHEN a search that is not the active one ends, its devices shall replace all the ones found before.
- **E03-REQ-101.9 — Its focus:** WHEN a search ends, the focus shall be on the first device found, else on "Search again".
- **E03-REQ-101.10 — Its heading:** The group shall go between "Recent devices" and "Other ways", under "Found on your network: {count} · {age}", with "none" for no device.
- **E03-REQ-101.11 — Another place:** IF a place other than this computer's networks was searched, THEN that heading shall be "Found on {where}: {count} · {age}".
- **E03-REQ-101.12 — Its places:** That `{where}` shall name the search's place and the active search's, each once, with a comma between them.
- **E03-REQ-101.13 — A long place:** IF that heading does not fit, THEN `{where}` shall be cut with `…`, and the count and the age shown whole.
- **E03-REQ-101.14 — Its age:** That age shall count from the end of the last search, in E03-REQ-120.6's words.
- **E03-REQ-101.15 — Its rows:** Each airOS device found, and no other one, shall have the row that `discovery_line` gives, in the Python's order.
- **E03-REQ-101.16 — Its help line:** With the focus on a found device, the help line shall say the Python's "{count} device(s) on {where}. …" with its legends.
- **E03-REQ-101.17 — It stays:** The group shall stay, with its age, after a connection and after a session, until another search replaces it.
- **E03-REQ-101.18 — Back to its row:** WHEN its data, or a connection with no session, goes back to the list, the device's row shall have the focus.

Nobody answered:

- **E03-REQ-137 — States:** Each screen shall show the states of EXPERIENCE.md#state-patterns.
- **E03-REQ-137.3 — Nobody:** With no device found, the group shall say the Python's "No airOS antenna answered on {where}." and its reasons.
- **E03-REQ-137.4 — The active search's hint:** After them, unless an active search ended since the last search, the group shall say the Notes' text of the active search.
- **E03-REQ-137.5 — A small window:** IF the group and "Other ways" do not fit whole in the list's place, THEN the group shall have its first sentence alone.
- **E03-REQ-137.6 — In the help:** WHILE the group has no device, `?` shall have those reasons and that hint whole.
- **E03-REQ-137.7 — Its bullets:** The lines of a reason after its first one shall start where its text does, in the group and in `?`.
- **E03-REQ-105 — No IPv4:** IF this computer has no IPv4 address outside 127.0.0.0/8, THEN a search shall say `NO_IPV4` and blame nothing else.
- **E03-REQ-105.1 — In the group:** That text shall take the place of the reasons and of the hint, at every size.
- **E03-REQ-105.2 — Nothing asked:** That search shall send nothing, and show its progress only while a name resolves.
- **E03-REQ-105.3 — Loopback:** A place in 127.0.0.0/8 shall be searched all the same.
- **E03-REQ-105.4 — The active search:** IF the active search cannot ask for that reason, THEN a notice titled "Active search" shall say it, with the list as it was.

The active search:

- **E03-REQ-104.9 — One form:** "Active search: …" shall open one form, with "Where" and "Ports" and the Python's text of each as its help.
- **E03-REQ-104.10 — Where it starts:** "Where" shall start with the active search's place, if one ended since the last search, else with the text of E03-REQ-104.3's box.
- **E03-REQ-104.11 — Its ports:** "Ports" shall start with the last ports that it asked, else `--ports`, else `443, 80`.
- **E03-REQ-104.12 — What is wrong:** IF a field is not valid, THEN the form shall say the Python's reason beside it, with both texts as typed.
- **E03-REQ-104.13 — Its progress:** Its progress shall say the Python's text of each round over a meter of `done` of `total`.
- **E03-REQ-104.18 — Before it asks:** Until the first round, that progress shall say the Python's "Asking each address for its web…".
- **E03-REQ-104.14 — It adds:** WHEN the active search ends, the devices found shall be those of before with what it found, as `merge_active` joins them.
- **E03-REQ-104.15 — Its notes:** WHEN it ends or is stopped, one notice titled "Active search" shall say its notes, if it has any.
- **E03-REQ-104.16 — An old TLS:** That notice shall also say `--active-scan`'s text of the addresses whose TLS this version does not support.

A found device:

- **E03-REQ-106 — A found device:** WHEN the user chooses a found device, the program shall show its data as EXPERIENCE.md#a-found-device says.
- **E03-REQ-106.1 — Its page:** That page shall have the device's name as its heading, else its IP, over every row and note of `format_discovered`.
- **E03-REQ-106.2 — Its buttons:** It shall have "Connect", with the focus, and "Back".
- **E03-REQ-106.3 — A tall one:** IF the page is taller than its place, THEN it shall scroll, with the system's marks.
- **E03-REQ-106.7 — Its end first:** Enter shall press a button of that page only once its end was in sight, as in a notice.
- **E03-REQ-106.4 — Connecting:** "Connect" shall connect to its IP, or to its web's URL when that is not on its usual port.
- **E03-REQ-106.5 — Whose user:** The program shall connect to a found device with the user of `-u`, else none, as to a typed address.
- **E03-REQ-106.6 — Back:** "Back" and Esc shall go back to the list with nothing sent.
- **E03-REQ-107 — No first setup:** IF a found device waits for its first setup or keeps its factory password, THEN the program shall offer no "Connect" for it.
- **E03-REQ-107.1 — Its note:** For that device, the page shall say the Notes' text in place of the Python's note of it.
- **E03-REQ-107.2 — No other promise:** For that device, the page shall not say that this computer can connect.

Texts and drawing:

- **E03-REQ-78 — Screens tested:** Each widget and section shall have `TestBackend` tests at 98×30, 80×22 and 60×18, in both languages and both sets of colors.
- **E03-REQ-140 — Narrow lists:** Each list with columns shall drop and cut its columns in the order of EXPERIENCE.md#lists-in-a-narrow-window.
- **E03-REQ-140.1 — A found device's row:** IF a found device's row does not fit, THEN it alone shall lose its airOS version, then its mode, and then have its name cut.
- **E03-REQ-140.2 — Whole:** The help line shall start with that row whole while it has the focus.
- **E03-REQ-141 — Today's words:** Each screen shall use the Python's msgid wherever the Python has one.
- **E03-REQ-142 — New texts:** `airos-tui-catalog` shall hold each new text of the `ux-epic`'s table, with its Spanish.
- **E03-REQ-142.2 — The Notes' ones:** `airos-tui-catalog` shall hold the new texts of the Notes, and none that this story leaves unused.
- **E03-REQ-143 — Two languages:** Every screen shall show its texts in the language that the user chose (INV-9).

The journeys (C21, AD-58):

- **E03-REQ-144 — Journeys:** `tests/compare_journals.py` shall drive both interfaces through C21's steps, each in a tmux of its own inside the case's namespace.
- **E03-REQ-145 — Not live:** In a step that is not live, both programs shall send the same requests in the same order (INV-1).
- **E03-REQ-146 — Live:** In a live step, both programs shall send the same distinct requests, each first in the same order, with mean intervals within 20 %.
- **E03-REQ-147 — Named differences:** The script shall take out only C21's named differences, and fail when one is missing or another appears.
- **E03-REQ-148 — Cases:** The comparison shall run C21's cases, locally and in CI's `rust` job.
- **E03-REQ-148.4 — This story's cases:** The script shall have the two journeys of the table below.
- **E03-REQ-148.5 — Something sent:** IF a search's step has no datagram, or the active one's no request, in either journal, THEN the script shall exit with 2.

What it writes:

- **E03-REQ-150 — Differences written:** Each story that brings a difference of the `arch-epic`'s or the `ux-epic`'s tables shall write it in `docs/design.md`.
- **E03-REQ-150.3 — Its places:** `docs/design.md` and the doc comments of `rust/airos-tui` shall say what the list does now.

| Journey | Its steps | Its named differences |
| --- | --- | --- |
| The search | With `--target`, on an antenna that answers discovery: an empty address, "Search again", "Search at an address" with another address where it answers, its data, "Connect", HTTP taken, the password, Status, leaving | `daily_check`, `status_every_second` |
| The active search | With `--target` and `--ports 80`, on an antenna that hears discovery and does not answer it: an empty address, which finds nobody, the active search as its form starts, the device's data, "Connect", HTTP taken, the password, Status, leaving | `daily_check`, `status_every_second` |

## Invariants & Boundaries

- Binding invariants: `INV-1` (same behavior toward the antenna), `INV-3` (tests on 127.0.0.160 to 127.0.0.199 or in a namespace), `INV-7` (what the compiler checks: no `unsafe`), `INV-8` (nothing leaves the user's networks unasked), `INV-9` (two languages).
- Must not change: the Python program and its catalog; what `--discover` and `--active-scan` print, send and exit with; what each search asks and at which rate; the units and their recordings; story 11's connecting, its forms and its six journeys.
- Replaced, of story 11: E03-REQ-99.2's rows, E03-REQ-99.3 (no row that searches) and E03-REQ-99.12 (an empty address goes back to the list).
- Out, the search from this computer in Tools, `→` on the antenna that is connected, and "You are connected to this device.": story 15.
- Out, CDP and LLDP: the Python's screens do not listen for them, and only `--discover` does.
- Out, the first setup itself (E08), and UJ-1 whole (story 14).

## Verification

"The program" is `airos-tui`'s interface with its real sections, on the Rust simulator, on a web of written answers or beside an answerer of discovery of the test, with keys of the test and a `TestBackend`. "Networks" are those of a namespace. "A clock" and "a resolver" are of the test. "Three sizes" are 98×30, 80×22 and 60×18, in both languages and both sets of colors.

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E03-REQ-101.1, INV-8 | The list with no recent device and with three, 5 s with no key and then ↑↓ over every row, in networks | "Another address…", the search's row, "Forget these devices" with recent devices only, "Program…"; no other row that searches; no datagram and no connection | `cargo test`, `/proc/net/snmp` |
| E03-REQ-101.2, E03-REQ-101.3, E03-REQ-101.4 | That row, and the address box empty, with spaces and with a no-break space, each with no `--target`, with `--target 127.0.0.160`, with `--target http://127.0.0.160:8080/` and with `--target 255.255.255.255`; the empty box after a search at 127.0.0.161; and that row after `airos-tui 127.0.0.170`, which failed | The networks' broadcast for the first and the last one, 127.0.0.160 for the other two; 127.0.0.160 again, not 127.0.0.161; the networks, not 127.0.0.170 | `cargo test` |
| E03-REQ-104 to E03-REQ-104.2 | A first search that finds one device, and one that finds none; then a search at 127.0.0.161, an active one at 127.0.0.170, and "Search again" | The three rows in place of the first one, both times; asked at 127.0.0.161 | `cargo test` |
| E03-REQ-104.3 to E03-REQ-104.5 | "Search at an address": after a search on the networks, and after one at 127.0.0.161 and an active one at 127.0.0.170; accepted empty, with `255.255.255.255`, ` 127.0.0.160 `, `127.0.0.160:443`, `https://127.0.0.160/x` and 127.0.0.160/30; Esc in it | The Python's texts; an empty field, and 127.0.0.161; the networks twice, 127.0.0.160 three times, and each address of the range; the list, with nothing sent and the focus on that row | `cargo test` |
| E03-REQ-104.6, E03-REQ-104.8, E03-REQ-104.19 | In that box: 10.0.0.0/8, 10.3.0.0/33, `nobody?.invalid` typed with a `c` before it, and then a good place; a list with two devices behind it | Each reason in the Python's words beside the field, with what was typed, its `c` and its `?`; nothing sent; both devices with their age after Esc, and the focus on that row; the good one searched | `cargo test` |
| E03-REQ-104.7, E03-REQ-104.8, E03-REQ-104.17, E03-REQ-104.19 | `--target 10.0.0.0/8` and one that does not resolve, with the first row and with an empty address; then "Search at an address"; and "Search again" at a name that does not resolve any more | The notice with the reason; the three rows with no group, the focus on "Search again", and that place in the box; the group and the focus as they were | `cargo test` |
| E03-REQ-101.5, E03-REQ-102.1, E03-REQ-102.2, E03-REQ-14 | A resolver that takes 10 s, in the box and in the active search's form: `c`, `?`, Esc in each, 1 s after; one that answers at once the first time and then takes 10 s; and another search at once after each Esc, still open as the first name resolves | The progress, with no box; the colors and the help at once; the list 0.5 s after Esc at most; nothing sent when the resolver answers; the other search whole, in its own time | `cargo test` |
| E03-REQ-101, E03-REQ-101.6, E03-REQ-101.7, E03-REQ-101.19 | A search on a clock, with `--timeout 10` and without, at three sizes, with 0 and 10 recent devices and the focus on the last row; one behind a resolver of 2 s | "(about 3 s)…" with 3, 2 and 1 s left, in the place of the group, whole and in sight; the rest of the list as it was, with no focus; 3 s left until it asks; over at 3 s | `cargo test` (`TestBackend`) |
| E03-REQ-14, E03-REQ-102, E03-REQ-102.2 | Two devices that answer at 0.2 s and 2 s: Esc at 1 s, in the first search and in a search again; the same at 127.0.0.161, after a search elsewhere, and then "Search again" | The first device alone, with its age and the three rows; no datagram in the next 3 s; asked at 127.0.0.161, whole, which finds both | `cargo test` |
| E03-REQ-102, E03-REQ-102.1, E03-REQ-102.2 | The active search of a /24 where one web answers and the others hold their connection: Esc after the first answer; then the same search again at once | That device with the ones of before; the list 0.5 s after at most; no new connection after it; the second search asks each address once, with nothing of the first one in it | `cargo test` |
| E03-REQ-102.3 | Esc before anybody answers: in the first search, from its row and from an empty address; in "Search again" and in a search at another place, with two devices found 5 min before; in the active search at another place and with other ports, and then its form | The first list, with no group, no second-level row and the focus where it was; both devices with "5 min ago", and the next "Search again" at the former place; the group as it was, with the active search's hint if it had it, and the form as it started before | `cargo test` |
| E03-REQ-102.4 | A search whose socket cannot be opened, and one that panics after a device was found; the same with the active search | The error's notice, and "Unexpected error" with `last-error.txt`; the list as it was, and with that device; the keys go on | `cargo test` |
| E03-REQ-103 to E03-REQ-103.4 | During each search: Enter, ↑↓, ←, Tab, letters, `c`, `?` and Esc in the help; Esc and Enter in the turn in which it ends; and Ctrl+C, in a pseudo-terminal | Nothing for the first ones, also once it ends; the colors; the help, and the search goes on under it; "Esc stop" on the keys row, and nothing that opens or leaves; the list, still there; exit 0, 0.5 s after at most | `cargo test` |
| E03-REQ-101.8, E03-REQ-101.9, E03-REQ-104.14 | A search that finds A and B, an active one that finds B and C, and a search again that finds B; one that finds none | A, B and C, with B once and its web in its data; B alone; "none"; the focus on A, on A, on B and on "Search again" | `cargo test` |
| E03-REQ-101.10 to E03-REQ-101.13, E03-REQ-101.16 | Searches of the networks; of 127.0.0.160; of the networks and then actively of 127.0.0.160/30; of the networks twice, the second one active; of 127.0.0.160 twice too; of `255.255.255.255`; of a name of 60 letters; each with devices and with none, at three sizes | "Found on your network: 2 · 0 s ago"; "Found on 127.0.0.160: 2 · …"; "Found on your networks, 127.0.0.160/30: …"; "Found on your network: …"; "Found on 127.0.0.160: …"; "Found on your network: …"; the name cut, with its count and its age; "none" | `cargo test` (`TestBackend`) |
| E03-REQ-101.14, E03-REQ-101.17 | On a clock: 59 s, 60 s and 125 s after a search with no key; then an active one; a connection that fails, "Program" and back, the devices forgotten, and a session of 10 min, from a found device, that ends; then "Search again" and the active search's form | "59 s ago", "1 min ago", "2 min ago" and "0 s ago"; the same group after each one, with its age, and nothing sent; that antenna's recent row with the focus after the session; the same place, active place and ports | `cargo test` |
| E03-REQ-101.15, E03-REQ-101.16 | Answers of an AP, a station, an airOS 6, one with no name, a UniFi, one that waits for its first setup and one with its factory password; the last two alone and together; and an active search at another place after it | The Python's rows in the Python's order, no UniFi in them nor in the count; its sentence, with each legend of `setup_legend`, and with "and, with the active search, {scanned}" | `cargo test`, beside the Python's functions |
| E03-REQ-101.18, E03-REQ-106.6 | The second of three devices: "Back", Esc, a connection that nobody answers, Esc in its form; the same with one found at port 8080, with two devices of one IP, with one that is a recent device too, and with a recent device that another program adds meanwhile; then "Another address…" | The list with the focus on that device in its group, each time; nothing sent by the first two; the box with the address that did not answer | `cargo test` |
| E03-REQ-137.3, E03-REQ-137.4 | Nobody at 127.0.0.170: a search, then an active one, then a search again | The sentence with its place, the reasons and the hint; "No airOS antenna answered on 127.0.0.170 and, with the active search, 127.0.0.170." and the reasons, no hint; the first text again | `cargo test` |
| E03-REQ-137.5 to E03-REQ-137.7, E03-REQ-105.1 | The same at three sizes with 0, 1 and 10 recent devices; with no IPv4; `?` in each | All of it at 98×30, each second line of a reason under its text; the sentence alone at 80×22 and 60×18, with "Search again" in sight; `NO_IPV4`'s text at every size; the help with the reasons whole | `cargo test` (`TestBackend`) |
| E03-REQ-105 to E03-REQ-105.4 | A namespace with loopback alone: the first row, "Search at an address" with 10.3.0.1 and with 127.0.0.160, the active search of the networks and of 127.0.0.160; and an address that arrives after the first one, 5 s before "Search again" | `NO_IPV4`'s text at once, with no other reason and nothing sent, twice; the device; the notice and the list as it was; the device; the same text for those 5 s, and then a search | `cargo test` |
| E03-REQ-104.9 to E03-REQ-104.11 | The active search's form: after a search on the networks, after one at 127.0.0.161, after an active one at 127.0.0.160 with `80, 8080`, and after one more at 127.0.0.161; with `--ports 8443` and without; accepted with "Where" blank and as `https://127.0.0.160/x`; at three sizes | One form with both fields and each one's help; empty, 127.0.0.161, 127.0.0.160 and 127.0.0.161; `80, 8080` in the last two, `8443` and `443, 80`; the networks, and 127.0.0.160; "Search" and "Back" | `cargo test` |
| E03-REQ-104.12, E03-REQ-104.8 | Ports empty, `0`, `80,x` and `65536`; `10.0.0.0/8`, a name with a `c` that does not resolve; both wrong at once | The Python's reason beside its field, both texts as typed; nothing sent; the list as it was after Esc, with the focus on that row | `cargo test` |
| E03-REQ-104.13, E03-REQ-104.18 | An active search of 8 addresses, behind a resolver of 1 s, 3 of which answer in the second round alone, at three sizes | "Asking each address for its web…"; then "Asking 8 addresses for their web: {done} done…" from 0 to 8, then "Asking again the 3 addresses …" from 0 to 3, each over its meter | `cargo test` (`TestBackend`) |
| E03-REQ-104.15, E03-REQ-104.16 | The active search of networks of a /24 and a /20, whole and stopped; of a /20 alone; of an address whose TLS is not supported, alone, beside an antenna, and with that same address found before by discovery; with neither | One notice with the note, both times; the note, and the same devices, with no web asked; the address, twice, and no notice for the one found before; no notice | `cargo test` |
| E03-REQ-101.4, E03-REQ-104.11 | The same places and ports through `--discover`, `--active-scan` and the screens | The same datagrams and requests, with the same headers, in each journal | `cargo test` |
| E03-REQ-106 to E03-REQ-106.3, E03-REQ-106.7 | The data of each device of E03-REQ-101.15, at three sizes; a name and an SSID of 64 characters | The Python's rows and notes, whole; "Connect" with the focus, and "Back"; at 60×18, Enter scrolls first and connects only at the end | `cargo test` (`TestBackend`) |
| E03-REQ-106.4, E03-REQ-106.5 | "Connect" on one found by discovery, one at `http://…:80`, one at `https://…:443`, one at `https://…:8443`; with `-u`, with `AIROS_PASSWORD`, and with a recent device of the same address whose user is `admin` | Its IP three times, and the URL; no form only with both `-u` and the password; else the form, with `-u`'s user, or `ubnt` without it, and never `admin` | `cargo test` |
| E03-REQ-107 to E03-REQ-107.2 | One that waits for its first setup and one with its factory password, found actively; the first one again after a search again, with discovery alone, and "Connect" | Only "Back"; the Notes' text of each, no "connecting to it" and no "you can connect"; "Connect", and then story 11's notice | `cargo test` |
| E03-REQ-140 to E03-REQ-140.2 | Rows that fit whole, by one column, and not by one, five and thirty, beside a short one; with a name in characters of two columns, and one that is `A · B`; with `⚠` | Whole; with no version; with no mode either; with the name cut and its model there; the short row whole beside them; the whole row first in the help line of each cut one | `cargo test` (`TestBackend`) |
| E03-REQ-78, E03-REQ-137, E03-REQ-141 to E03-REQ-143, INV-9 | The list in each state, both boxes, both progresses, the data and `?` in each, at three sizes, with the released catalog; the catalog | Each text whole, scrolled or cut with `…` and whole in the help line; the Python's msgid where it has one; the Spanish of both tables; every symbol in the console's font or in its fallback table; no entry that nothing uses | `cargo test` (`TestBackend`) |
| E03-REQ-144 to E03-REQ-148.4 | `compare_journals.py`, with its eight journeys and the searches of today; the Python in the Rust program's place | "equal" for each, exit 0, both times | CLI, CI |
| E03-REQ-148.5 | Journals written by hand, of a search's step and of an active one's, equal and empty in both | Exit 2, with the name of the step | `tests/run.py`, with `AIROS_SIM=rust` |
| E03-REQ-150, E03-REQ-150.3 | `docs/design.md`, `rust/airos-tui`'s doc comments; `airos_tui/`, `airos_simulator/` and `rust/units/` in the story's commit | The differences of the Notes, and no other of this story; no sentence that says the opposite; nothing changed in the three folders | Review |

Verify: in a terminal, `airos-tui --target` on the simulator finds the antenna from its list, shows its data, connects and disconnects, and the antenna is still among the ones found; `python3 tests/compare_journals.py` finds its eight journeys equal, but for C21's named differences; CI is green.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/epic-read-only-connection.md, sections Requirements (E03-REQ-14, E03-REQ-78, E03-REQ-101 to E03-REQ-107, E03-REQ-137, E03-REQ-140 to E03-REQ-148, E03-REQ-150), Notes
- design — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, sections Connect, Searching, A found device, Writing an address, Lists in a narrow window, State patterns
- design — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/ux-epic-read-only-connection.md, sections Microcopy and accessibility, System impact and deferred
- design — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/mockups/screens.txt, pictures E1 and E2
- design — _bmad-output/initiative-rust-port/ux-system-rust-port/EXPERIENCE.md, sections Component Patterns, Forms, Texts that do not fit, State Patterns
- design — _bmad-output/initiative-rust-port/ux-system-rust-port/DESIGN.md, sections Layout & Spacing, Components
- architecture — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, sections AD-50, AD-54, AD-56, AD-58, Differences with the Python
- contract — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, sections interface_channel (C19, before_connecting), journeys (C21), searches (C11, amended), command_line (C14, amended)
- port rules — rust/RULES.md, Product crates, Errors, Messages, Clock and random, Tests

## Notes

- Decision: 2026-12-29 (the maintainer) — A search stopped before anybody answered leaves the list as it was (E03-REQ-102.3).
- Decision: 2026-12-29 (the maintainer) — What was found stays, with its age, until another search replaces it: also after a connection and after a session (E03-REQ-101.17).
- Decision: 2026-12-29 (the maintainer) — For a device with no first setup, a new note takes the place of the Python's, which says that connecting does it (E03-REQ-107.1). The `ux-epic` had both, one under the other.
- Decision: 2026-12-29 (the maintainer) — The group's heading names the place, when it is not the user's networks (E03-REQ-101.11).
- Decision: 2026-12-29 (the maintainer) — Where the reasons of a search with nobody do not fit, the group has its first sentence, and `?` the rest (E03-REQ-137.5, E03-REQ-137.6).
- Decision: 2026-12-29 (the maintainer) — A first search whose place is refused, as a bad `--target`, leaves the list with the other places to search (E03-REQ-104.17), as the Python.
- Decision: 2026-12-29 (the maintainer) — The new texts, for `airos-tui-catalog`, beside the `ux-epic`'s table. The last two took the place there of "This version cannot do its first setup yet: …":

| Where | English | Spanish |
| --- | --- | --- |
| The found group, elsewhere | Found on {where}: {count} · {age} | Encontradas en {where}: {count} · {age} |
| The found group, with nobody | The active search also finds antennas with discovery off: it asks each address for its web, without a user or password. | La búsqueda activa encuentra también las antenas con el descubrimiento apagado: pregunta a cada dirección por su web, sin usuario ni contraseña. |
| The search's progress | {seconds} s left | faltan {seconds} s |
| The active search's form | Where | Dónde |
| Both boxes | Search | Buscar |
| A device's data | It waits for its first setup (country, language and its terms, and the administrator). This version cannot do it yet: use its web, or airos-tui 2.x. | Espera su primera configuración (país, idioma y sus términos, y el administrador). Esta versión todavía no la hace: usa su web, o airos-tui 2.x. |
| A device's data | It still has the factory user and password. This version cannot set new ones yet: use its web, or airos-tui 2.x. | Conserva el usuario y la contraseña de fábrica. Esta versión todavía no puede poner otros: usa su web, o airos-tui 2.x. |

- Decision: 2026-12-29 (the maintainer) — The differences with the Python that go in `docs/design.md` (E03-REQ-150):
  1. The searches are in the connection list, and Esc stops one and keeps what answered. In the Python they are a screen of their own, and only Ctrl+C ends one, with the program.
  2. A search that was stopped before anybody answered leaves the list as it was.
  3. What was found stays after a connection and after a session. The Python forgets it as its screen closes.
  4. A place that cannot be searched, or ports that are not, are told beside their field, with what was typed. The Python shows a box, and what was typed is lost.
  5. A bad `--target` is told in a notice, and then the list offers the other places. The Python also says that no antenna answered there.
  6. The active search asks where and which ports in one form.
  7. After an active search, the addresses whose TLS this version does not support are told, as `--active-scan` does.
  8. A device that waits for its first setup, or keeps its factory password, offers no "Connect", and its note says so.
  9. In a narrow window a found device's row loses its version and its mode, and in a small one the reasons of a search with nobody are in `?`.
- Decision: 2026-12-29 (the maintainer) — After a first search whose place was refused, an active search names its own place alone, in the heading and in the texts: nobody was asked in the other one. The Python names both. It goes in `docs/design.md` with the fifth difference.
- What changed in the `ux-epic` with this: Connect's heading for another place; Searching, for a small window and a stop with nobody; A found device's note, and its new text in the table; `NO_IPV4` in State patterns, which takes the place of the reasons, not of the group.
- Medium risk: it asks antennas nothing that `--discover` and `--active-scan` do not already ask, with the same code, and logs in to none.
- Tried with the Python on 2026-12-29, in tmux inside `unshare -rn`, on the Rust simulator: an address left empty searches at `--target`, with three datagrams in its 3 s; the active search with ports 443 and 80 of one address is one `GET /api/info/public`; connecting then asks `GET /` and the HTTP question. With a bad `--target`, its box and then "No airOS antenna answered on 10.0.0.0/8.". With loopback alone, `NO_IPV4` at once in the list, and in a box for the active search.
- The simulator answers discovery at 127.0.0.1 alone, also with `--mgmt-ip`: its control API's `serve_discovery` adds each other address, with no `--discovery` too, so a step's `before` is enough. With `discovery.status` at `disabled` in its running configuration, it writes each datagram in its journal and answers none: that is the second journey's antenna. With nobody at that port, the step would be empty.
- In a journey, "Found on" is still in sight as the next search starts: wait first for the progress, and then for the group.
- `getaddrinfo` cannot be stopped: a name that does not answer leaves its thread behind, as the network does with the active search (AD-41). `no_address_for` resolves too.
- What the code lacks for this:
  - `Act::Searches` runs its closure, but nothing brings what a search found to the section but its `tick`; and the list is made anew after each connection, so what was found has to live beside `Known`.
  - `List` has groups of rows alone: a group of text, or of a progress, with no focus in it, is new.
  - `Row` is cut at its last cell: a found device's row is one text, and what goes first is in its middle. The unit's `discovery_line` gives it whole.
  - `discover.rs` has `NOBODY_HINT`, `ACTIVE_HINT`, `NO_IPV4`, `no_address_for`, `checked` and `note_old_tls`, all private to the command line.
  - `Progress` counts the seconds since it started, in a box.
  - `airos-tui-io`'s `discover` resolves its place again at each query, by itself, and sends without a look at its stop: it needs the resolver from who calls it, as `target_problem` does, and to look at the stop after it (E03-REQ-102.2).
  - A search that ends has no way to tell a notice: `Act::Tells` comes only from a key. Nor to drop the keys typed before its end was drawn (E03-REQ-103.3), as the window does for a box that opens by itself.
  - `ui::text::wrap` does not indent what follows a bullet: story 11 left it to this one.
