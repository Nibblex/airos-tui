---
title: 'The user connects from the list and reads Status live'
type: feature
ticket: '11'
created: '2026-12-28'
status: done
baseline_revision: '4532f3b148e653d4297ae87ab103a6fb74a1525d'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick, high-risk-adversarial, high-risk-edge-cases, high-risk-verification-gaps]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-the-user-connects-from-the-list-and-reads-status-live.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/ux-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/mockups/screens.txt, _bmad-output/initiative-rust-port/ux-system-rust-port/DESIGN.md, _bmad-output/initiative-rust-port/ux-system-rust-port/EXPERIENCE.md, _bmad-output/initiative-rust-port/ux-system-rust-port/mockups/screens.txt, rust/RULES.md, docs/design.md, airos_tui/cli.py, airos_tui/screens/app.py, airos_tui/device/status.py, rust/airos-tui/src/lib.rs, rust/airos-tui/src/cli.rs, rust/airos-tui/src/app/section.rs, rust/airos-tui/src/app/link.rs, rust/airos-tui/src/app/state/mod.rs, rust/airos-tui/src/app/state/came.rs, rust/airos-tui/src/app/state/drawn.rs, rust/airos-tui/src/ui/frame.rs, rust/airos-tui/src/ui/list.rs, rust/airos-tui/src/ui/scroll.rs, rust/airos-tui/src/ui/notice.rs, rust/airos-tui/src/ui/asked.rs, rust/airos-tui/src/ui/form/mod.rs, rust/crates/airos-tui-flows/src/channel.rs, rust/crates/airos-tui-flows/src/connect.rs, rust/crates/airos-tui-flows/src/session.rs, rust/crates/airos-tui-flows/src/sections.rs, rust/crates/airos-tui-flows/src/live.rs, rust/crates/airos-tui-io/src/recent.rs, rust/units/device-status/src/port/rows.rs, rust/units/device-status/src/port/status.rs, rust/units/device-tools/src/port/align.rs, rust/airos-tui/tests/stage/mod.rs, rust/airos-tui/tests/pty/mod.rs, rust/airos-tui/tests/screens/mod.rs, rust/crates/airos-tui-flows/tests/face/mod.rs, tests/compare_journals.py, tests/_apart.py, tests/test_compare_journals.py]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E03-REQ-46, E03-REQ-58, E03-REQ-78, E03-REQ-79, E03-REQ-96, E03-REQ-97, E03-REQ-99, E03-REQ-100, E03-REQ-108, E03-REQ-109, E03-REQ-110, E03-REQ-111, E03-REQ-112, E03-REQ-113, E03-REQ-114, E03-REQ-115, E03-REQ-116, E03-REQ-117, E03-REQ-118, E03-REQ-119, E03-REQ-120, E03-REQ-122, E03-REQ-137, E03-REQ-138, E03-REQ-139, E03-REQ-141, E03-REQ-142, E03-REQ-143, E03-REQ-144, E03-REQ-145, E03-REQ-146, E03-REQ-147, E03-REQ-148, E03-REQ-149, E03-REQ-150; INV-1, INV-3, INV-4, INV-5, INV-7, INV-8, INV-9

**Problem:** The interface of story 10 has no real section and nothing opens it: `airos-tui` alone says that it only searches. No check compares what both interfaces send.

**Approach:** `airos-tui` opens on the list of recent devices, connects, shows Status live, and disconnects or leaves. A new folder, `sections/`, has the list, Status and Program, on the loop of story 10 and the flows of stories 8 and 9. `compare_journals.py` drives both programs in tmux through six journeys.

## Boundaries & Constraints

**Always:** INV-1 — the flows' requests, order and rates; moving in the panel, Program and disconnecting send nothing. INV-3 — tests on 127.0.0.160 to 127.0.0.199, or in a namespace. INV-4 — made-up secrets only; `AIROS_PASSWORD` and a typed password in no file, standard error, `Debug` or cell. INV-5 — `recent.json` as the Python writes it. INV-7 — no `unsafe`, clippy clean, no circle, no file of `src/` over 600 lines, no function over 100. INV-8 — nothing sent until the user chooses, unless `DEVICE` is given. INV-9 — every text through `tr()`, the Python's msgid where it has one. The ticket's clauses are the rules, and its Verification table has the exact inputs of each row below: each input is a case.

**Never:** a change in `airos_tui/`, `airos_simulator/` or `rust/units/`; what `--discover` and `--active-scan` print, send or exit with; the rules of the channel, the questions, the panics and the signals of story 10; a row that searches, or a use of `--target` and `--ports` (3.12); Stations (3.13); Graphs, Alignment, airView (3.14); Tools (3.15); `bench.py`, README.md, the release's notes and the measures (3.16); `--wait` and buttons that write (E04); the first setup and the daily check (E08); a package from crates.io that `rust/Cargo.lock` does not have; a difference with the Python beyond the ticket's nine; a push without the maintainer's yes right before it.

## I/O & Edge-Case Matrix

"Script": the real sections, the session's commands run by a script of the test. "Antenna": the real sections on the real session's thread, on written answers or the Rust simulator. "Pty": the program itself in a pseudo-terminal. "Drawn": `TestBackend` at three sizes, in both languages and both sets of colors.

| ID | Scenario | Expected Output / Behavior | Kept by (`rust/airos-tui/tests/` unless said) |
|----|----------|---------------------------|---------|
| E03-REQ-96, 97, 118, 118.1 | The command lines, the signals, no terminal, ← and Esc in the list | the list; the ticket's exit codes; `-- --discover` is an antenna's name | Pty, `opens.rs` |
| E03-REQ-96.1 to 96.4 | `--help` beside the Python's | its texts whole, a usage that starts with `airos-tui`, no `--wait`, the password's sentence last | `cli.rs` |
| E03-REQ-97.7, 110 to 110.2 | Each protocol; HTTP alone, taken and refused | every connection has the line's; one question for each address, with the warning's border | Antenna, `connecting.rs`; Drawn, `asked.rs` |
| E03-REQ-99 to 99.4, 99.9, INV-8 | 0, 1, 10 and 11 devices, no JSON; 5 s with no key | the ticket's rows, groups and bar; no connection and no datagram | Drawn, `list.rs`; `/proc/net/snmp`, `opens.rs` |
| E03-REQ-99.5, 99.6, 109.1 | A user known or not, with `-u`, with `AIROS_PASSWORD` | the help line says what Enter does | Script, `list.rs` |
| E03-REQ-99.7, 99.8, 99.14 | Coming back from each row; `recent.json` changed meanwhile | read again; the focus on that row, or on the first | Script, `list.rs` |
| E03-REQ-99.10 to 99.13 | The address box: how it starts, an empty one, spaces | the last tried, the newest, `192.168.1.20`; the list with nothing sent; no space | Script, `list.rs` |
| E03-REQ-100, 100.1 | `DEVICE` that answers, that does not, that is no address | no list before the first connection ends | Antenna, `connecting.rs` |
| E03-REQ-108 to 108.5 | Forgetting: no, Esc, yes; a folder that cannot be written; a file already gone | "Keep them" first; only `recent.json` goes; "Error", and the list as it was | Script, `list.rs` |
| E03-REQ-109, 109.2, 109.3, 111 to 113 | The form for a new address, after a session, after another address; a wrong password; each error; Esc | one form, nothing of another address; the reason beside an empty password; the notice, then the list | Antenna, `connecting.rs` |
| E03-REQ-114 to 114.4 | `AIROS_PASSWORD` right, wrong, empty, none; A, B and A again; another one typed in its place | the ticket's rows of 114 | Antenna, `connecting.rs`; `airos-tui-flows/tests/connecting.rs` |
| E03-REQ-115, 116 to 116.4, 120, 120.1 | A status or a configuration that fails; Esc in "Reading…"; notices; a slow second status; airOS 6 | the panel with `…`, then Status with the focus; or the list with no panel | Antenna, `connecting.rs`; Drawn, `status.rs` |
| E03-REQ-120.2 to 120.6, 137.2 | The panel beside Status and Program; 59.9, 60 and 125 s | muted rows with their age, the sentence, no signal, no request | Script, `status.rs`; Antenna, `connecting.rs` |
| E03-REQ-58, 58.3 | Status entered 0.4, 2.9, 3 and 60 s after its status was asked | at once; plain, or muted until the next answer; one request a second | Antenna, `live.rs` |
| E03-REQ-122, 122.8, 122.17 | The unit's recordings, the simulator's and 200 random statuses | the rows of the Python's `format_status`, each once, in the groups' order | against `python3`, `groups.rs` |
| E03-REQ-122.1 to 122.7, 122.9, 122.18, 122.19 | One station, none, several, airOS 6, radio off | the ticket's groups, meters and warnings | Drawn, `groups.rs` |
| E03-REQ-122.10 to 122.13 | Values as wide as their half and one more; each key; readings while scrolled | two in a row only from 70 columns; every value whole; the same first line | Drawn, `sheet.rs`; Script, `status.rs` |
| E03-REQ-122.14 to 122.16 | A status that a unit refuses, after a good one and as the first | "Unexpected error" once, no request; the last good rows or `…`; entered again, a request | Antenna, `live.rs`; `airos-tui-flows/tests/sections.rs` |
| E03-REQ-137, 137.1, 138 to 138.6 | No answer at 2.9, 3 and 12 s; a refused connection; an answer that is an error; back again | the line, its seconds or its text; muted and plain again, the same scroll | Script, `status.rs`; Antenna, `live.rs` |
| E03-REQ-139 to 139.4 | The password asked again: right, wrong, Esc; 10 s with the box open | no request nor "Still trying" meanwhile; "Access denied" until it is entered again | Antenna, `live.rs` |
| E03-REQ-119 to 119.4 | Program from the list and from the panel | three rows and four; what each one does and says | Script, `list.rs` |
| E03-REQ-117 to 117.3 | Esc in the panel: each answer; how `recent.json` ends | the question, "Stay" first; the list with that antenna first | Script, `app.rs`; Antenna, `connecting.rs` |
| E03-REQ-78, 79 | Every screen of this story | whole, scrolled or cut; every symbol in the console's font | Drawn, each file above |
| E03-REQ-141 to 141.3, 142, 142.1, 143, INV-9 | The texts, `?` on each screen, the catalog | the Python's msgid where it has one, the new texts of the `ux-epic` and of the Notes, in both languages; the help of the list with and with no recent device; no entry that nothing uses | `catalog.rs`; Drawn |
| E03-REQ-46, 144, 144.1, 144.4, 145 to 149, 148.1 | The six journeys, one at a time, with the simulator changed between two steps | equal but for C21's named differences; both programs ended with 0 | `tests/compare_journals.py` |
| E03-REQ-144.2, 144.3, 147.1, 147.3, 148.3 | A program that shows nothing, or does not end; Ctrl+C; no tmux; the Python twice, and a copy with one more status | the screen and exit 2; nothing left; equal; exit 1 | `tests/test_compare_journals.py`, `AIROS_SIM=rust` |
| E03-REQ-145 to 147, 147.2, 147.4, 147.5 | Journals by hand, a fault in each | a difference told, with its step | `tests/test_compare_journals.py` |
| E03-REQ-148.2, 150, 150.2 | The workflows; what is written | both run the journeys; the nine differences, and no sentence that says the opposite | CI; review |
| INV-4 | Both passwords, through a form, a refusal, a panic and `--debug` | nowhere | Pty, `opens.rs` |

</frozen-after-approval>

## Code Map

Read on 2026-12-28 at `4532f3b`. "Tried" says that it was run.

**Flows** (`rust/crates/airos-tui-flows/src/`)
- `connect.rs` -- `logged_in` already asks HTTP once for each `Connect`, fills the form's password with `Connect::password`, skips the form with a user and a password, and probes again after a refusal. Missing: nobody hears that the given password was refused, and `ask_http`'s `Decision` has no border of a warning.
- `connect.rs` -- `remember_device` runs before `What::Connected`, so an antenna whose status then fails is already first in `recent.json`.
- `session.rs` -- `Reads::status` keeps every status that answered, also one that the step then refuses; `read_status` gives the session's one first. `snapshot()` lacks the airOS and `full_version()`.
- `sections.rs` -- `read_graphs` and `read_alignment` run their unit on the thread, `of_unit(…)?`: its slip ends the command as `End::Failed(Bug)`, which `came.rs` tells once and writes in `last-error.txt`. `read_status` runs none.
- `live.rs` -- `Failure::ends` is true for a refused login. `Reading::when` is when it was asked.
- `channel.rs` -- `Connected` has no user. `link.rs` drops the events of a command that was left, and gives those of one that was stopped.

**Interface** (`rust/airos-tui/src/`)
- `app/state/mod.rs` (451 lines of 600; if this story takes it over, its keys go to a file of their own beside it) -- `App::new` shows `owner.start()` and never calls its `enter`. `panel_key` ignores Esc. `Tab` does nothing with no session.
- `app/state/came.rs` -- `connects()` runs at `End::Stay`: the panel with the focus, no section entered. `no_session()` gives a new start only after a session. `bar()` gives `signal: None`; with no session the bar is empty.
- `app/state/drawn.rs` -- the content is the form, or the section; `boxed()` is the App's boxes alone.
- `ui/frame.rs` -- `Frame::key` takes Tab, `?` and `c`. In a small window Tab moves the focus between the panel and the content; beside it, hiding the panel sends its focus to the content.
- `ui/list.rs` (353 lines) -- no groups; `key` gives `Cancelled` for Esc and for ←; its hint of Esc is "back".
- `ui/form/mod.rs` -- C17's `Form` of one field draws itself as a box and gives its values: it serves the address with no change.
- `ui/notice.rs` -- `Confirmation::new(…).kind(Kind::Warning)` is the border. `ui/asked.rs` builds the one of a `Decision`.
- `ui/scroll.rs` -- `left` draws "↓ {count} more lines", `mark` the column; nothing draws "↑ {count} lines before". `ui/meter.rs` -- `value` is public, so `Token::Ink` and `Token::Muted` need no change.
- `ui/heading.rs`, `ui/help.rs`, `ui/text.rs` -- as they are.
- `cli.rs` -- `Options` has all that this needs. `help()` is one text, with the search's options alone.
- `lib.rs` -- `answer()` says E02-REQ-47's text and gives 2; `app::open::open(dir, debug, |look| App)` is what replaces it.

**Units** (never changed)
- `device-status` -- `status_groups(st, flavor, full_version, ntp, cfg, board)`, rows by `RowName` and groups by `GroupName`; `wlan_disabled(st)`. `cfg` is the original configuration, `ntp` is `device-system`'s `date_settings(cfg)["ntp"]` on airOS 8 and none on airOS 6 (`airos_tui/screens/app.py`, `show_status`).
- `device-tools` -- `align_link(status, "v8" or "v6", None)`: name, and each side's `signal` and `percent`; none with no link.
- `device-stations`' `stations()` reads fields that Status does not show and may refuse them: do not call it. The latency is core-config's `int` of `tx_latency`, and none where that fails.
- Two more paths, with `default-features = false`: `device-system` in `airos-tui-flows` (it has `device-status` and `device-tools`), and `device-status` in `airos-tui`, for `Group`, `GroupName` and `RowName`. `rust/Cargo.lock` gets those two lines and nothing else: build once without `--locked`, then look at its diff.

**Tests**
- `tests/stage/mod.rs` -- `Hours`, `Keys`, `Bench`, `Loop`, `Flows`: `Bench::new` fixes the owner `Stands`; let it take one. Its `connects` expects the focus in the panel: make its first section the quiet one, and press Esc.
- `airos-tui-flows/tests/face/mod.rs` -- `Site` (written answers), `Holding` (an antenna that waits when told), `configuration`, `status`. `tests/pty/mod.rs` -- `runs(process, …)` takes any `Command`: the program is `env!("CARGO_BIN_EXE_airos-tui")`.
- `tests/screens/mod.rs` -- `every`, `drawn`, `speaking`: each drawing is checked for its font and its background.
- `airos-tui-testing` -- `python(script, inputs)`, `recorded(unit)`, `made_status`, `made_station`, `Rng`, `whole_configurations`.
- `tests/cli.rs` -- `with_no_search_it_says_what_this_version_does` goes, and `the_help_has_each_option_in_both_languages` changes.
- `tests/_apart.py` -- `verdict` starts every case at once; `result_of` has no time limit; `start` gives no terminal. `compare_programs.py` and `compare_random.py` use it too.
- `tests/compare_journals.py` -- `Case`, `compared`, `difference`, `outcome`. `tests/test_compare_journals.py` runs the script on one search in jobs that have neither tmux nor dialog: they are needed only when a journey is chosen.
- Tried with the Python, in tmux inside `unshare -rn`: the six journeys, with `ESCDELAY=50`, `C-u` in dialog's box, `POST /__sim/call {"name":"set_password","args":["two"]}` and then `POST /__sim/state {"sessions":{"clear":true}}`. The keys of the Rust's field are Backspace, Delete, Home, End and the arrows: it has no Ctrl+U.
- The catalog has "Exit", "Connect", "Status", "Device", "Link with {name}", "Local signal", "Remote signal", "Latency", "Access denied", "Another address…" and "Forget these devices" from the Python, and "back", "open", "accept", "scroll" of its own. The other texts of the `ux-epic`'s table that this story shows are not there.

## Tasks & Acceptance

**Execution:** each step ends with its tests passing.
- [x] (orchestrator) `/var/tmp/e03s11-build/airos-tui-before` -- the debug binary of the baseline -- "Must not change"
- [x] `airos-tui-flows/src/{lib,channel,connect,prompt,session,sections}.rs`, new `look.rs`, `Cargo.toml`, `rust/Cargo.lock`, `tests/{connecting,prompt,session,sections}.rs`, `tests/face/mod.rs` -- `What::Refused`; `Connected::user`; `Snapshot`'s airOS and full version; `Decision::warns`; what the units give of a status, checked on the thread; the last status that could be shown -- E03-REQ-110.1, 114.3, 122.14, 122.16
- [x] `airos-tui/src/app/section.rs`, `app/state/{mod,came,drawn}.rs`, `ui/asked.rs`, `tests/{app,asked}.rs`, `tests/stage/mod.rs` -- the start section entered; the panel from `Connected`; the first section entered; a section's own box; what a section sees; the question of disconnecting; the bar -- E03-REQ-99.9, 100, 116 to 116.4, 117 to 117.2, 120.5, 137.2
- [x] `airos-tui/src/ui/{list,scroll}.rs`, new `ui/sheet.rs`, `ui/mod.rs`, `tests/{widgets,sheet}.rs` -- a list in groups; the lines before; a page of groups of rows -- E03-REQ-99.1, 122.9 to 122.13, 122.18, 122.19, 138.2, 138.5
- [x] `airos-tui/src/sections/{mod,known,connect,program,antennas}.rs`, `tests/list.rs` -- the list with its address box, its forgetting and Program; who gives the sections -- E03-REQ-99 to 99.14, 108 to 108.5, 114.3, 114.4, 119 to 119.4, 120.4
- [x] `airos-tui/src/sections/live.rs`, `sections/status/{mod,groups}.rs`, `Cargo.toml`, `rust/Cargo.lock`, `tests/{groups,status}.rs` -- Status: its groups, and its states -- E03-REQ-58.3, 116.2, 120.2, 120.3, 120.6, 122 to 122.19, 137 to 139.4
- [x] `airos-tui/src/{lib,cli,version}.rs`, `tests/{cli,opens,connecting,live}.rs` -- the program opens it; `--help` -- E03-REQ-96 to 97.7, 100, 109 to 118.1, INV-4
- [x] `airos-tui-catalog/locales/es.json`, `airos-tui/tests/{catalog,modules}.rs` -- the new texts in, those of E02-REQ-47 and of the old `--help` out; `app` and `ui` import nothing of `sections`, with a planted copy -- E03-REQ-141 to 143
- [x] `tests/_apart.py`, `tests/compare_journals.py`, `tests/test_compare_journals.py`, `tests/compare_random.py` (its docstring) -- the journeys -- E03-REQ-46, 144 to 149
- [x] `.github/workflows/{tests,release-rust}.yml`, `AGENTS.md` -- tmux and dialog before the comparison -- E03-REQ-148.2
- [x] `docs/design.md`, `contract.yaml` (C19: `Refused`, the user in `Connected`; C21: a step's cut) -- the nine differences, the map, the journeys; no sentence that says that it only searches -- E03-REQ-150, 150.2
- [x] (orchestrator) in a scratch clone, one planted fault at a time: each rule of `AIROS_PASSWORD`, of the list, of Status's groups and states, and of the comparison. Each one alone fails a test

**Acceptance Criteria:**
- E03-REQ-96: WHEN the user runs `airos-tui` on the simulator, the program shall go from an address to Status with a wrong password in between, disconnect to the list with that antenna first, and leave with 0.
- E03-REQ-148: WHEN `tests/compare_journals.py` runs, it shall find its six journeys equal, but for C21's named differences.
- Must not change: WHEN the story ends, `git diff` shall show nothing in `airos_tui/`, `airos_simulator/` or `rust/units/`, and the searches shall do what the baseline's binary does.

## Implementation Notes

**A status that a unit refuses is dropped by `Reads::made`,** for Status, Graphs and Alignment: the status before stays, and `Session::asks_first` then makes the next Status start with a request. It also makes a `Bug` of a unit's `ValueError`, which the Python's `_do` tells as "Unexpected error" (E03-REQ-122.14). `Error::from_unit` still gives an `Error::AirOS` for it, as the other calls of the units need.

**`look` takes the `Snapshot` whole**: `look(status, &Snapshot)`, which gives a `Sight` or the slip's text. The NTP client is read from the configuration there, on airOS 8 alone.

**`What::Refused` is about the password, not about who typed it.** It goes for any login refused with the password that `Connect` came with, so the session's thread needs to know nothing of `AIROS_PASSWORD`.

**A `Snapshot` changes no drawing by itself.** The section's `tick` says whether what it shows is another thing, so that a beat with the same data draws nothing.

**What a journey does besides the Design Notes.** `result_of` has a time limit of its own, over all of a program's (`LIMIT`); a SIGTERM ends the script as Ctrl+C does, with 130; a program that goes on once its terminal is closed is killed with its group; and a step that names a difference that C21 has not is an error of the script. A live step is cut as one that reads each second, right after one more request: no journey has one yet. `daily_check` is taken out first, as C21's list has it.

**`tests/modules.rs` found a circle** between `app/state` and its `keys` (`is_ctrl_c`), which is now in `mod.rs`; and `tests/catalog.rs`, which now sees that each entry of the Rust's own is a text of the code, found one that reached `tr` through a variable (`discover.rs`, the old TLS), now written in its call. What it prints is the same.

**100 faults were planted, one at a time, and 99 fail a test.** The other one changes nothing that is seen: the NTP client given on airOS 6, whose Status has no date (`_device_rows` reads it on airOS 8 alone). Two passed at first as `tests/sheet.rs` took 70 and 40 from `ui::sheet`: `it_shares_from_70_columns_and_a_meter_has_40` writes them. Two more needed an infinite latency and an infinite `count`, the only numbers that `int` refuses (`one_link`, `links_of_airos_6`). No code changed for them but a comment of `look.rs`.

**No test sees two of the review's fixes**, which were only read: that `app/open.rs` makes the `App` with the screen already open, and the `kill` of a case that has just started, in `_apart.result_of`.

## Plan Change Log

## Review Triage Log

First review, 2026-12-28, on `/tmp/opencode/e03s11.diff`. Where a path has no folder, it is of `rust/airos-tui/src/`, or `rust/airos-tui/` for `tests/`.

| Lens | # | Where | Claim | Verdict | Route | Evidence |
|---|---|---|---|---|---|---|
| verification-gap | 1 | `tests/connecting.rs` | nothing sees that a second antenna's Status does not start with the first one's rows | medium | patch | Filed evidence: `…` is asserted on first connections only, and `Antennas::start` is what clears `last`. |
| verification-gap | 2 | `tests/opens.rs` | an empty `AIROS_PASSWORD` is never given to the program itself | medium | patch | Filed evidence: only `Known::new` gets `Some("")`; no test runs the binary with it. |
| verification-gap | 3 | `tests/list.rs` | the value of the "Panel" row at 60×18 is not checked | low | patch | Filed evidence: `panel_in_sight` has a branch of its own for a small window, and `rows[1]` is read in the wide one alone. |
| verification-gap | 4 | `tests/list.rs` | the keys of Program's help are not checked | low | patch | Filed evidence: both tests assert its sentence, never Tab. |
| adversarial | 1 | `ui/sheet.rs`, `key` | PgUp from the end skips a line | medium | patch | 41 lines in 15 rows: End shows 27 to 40, `page` is 14, and from 13 only 13 lines fit beside both marks (13 to 25). Line 26 is never seen. |
| adversarial | 2 | `airos-tui-flows/src/connect.rs`, `logged_in` | `What::Refused` goes also for a request rejected after a good login | medium | patch | `AirOS::connect` ends with `status()`, whose `request` gives `Auth` with `Refusal::Rejected`; the guard matches any `Auth`. Against E03-REQ-114.3 and C19. |
| adversarial | 3 | `airos-tui-flows/src/sections.rs`, `read_status` | `asks_first` is lost if `look` panics | maybe-false | rejected | It needs a unit that panics on a status: they give `Err`, and the comparisons on random statuses have found none. It would be `low`: the panic is told at each entry. |
| adversarial | 4 | `app/open.rs`, `open` | with `DEVICE`, the connection starts before the screen is there | low | patch | `app(look)` runs `App::new`, which enters its start and sends `Connect`; `ends::hear` and `Screen::enter` come after it and may fail. |
| adversarial | 5 | `app/run.rs`, `drops` | a second Esc after cancelling a connection may leave the program | low | rejected | E03-REQ-84.4 drops keys for a box alone, and Esc in the list leaves (E03-REQ-118). While the thread ends, the keys no longer reach the list (edge-case 2). What is left is two Esc in one turn, and its fix is another rule. |
| adversarial | 6 | `cli.rs`, `sections/connect.rs`, `status/groups.rs` | texts that name what stories 12 to 15 bring | low | rejected | The intent has it so: the maintainer's decisions of 2026-12-28 in the ticket (no search until story 12, the help's texts, "Stations"), and README.md is story 16's. That `cargo install --branch rust-port` gets this build is told to the maintainer. |
| adversarial | 7 | `tests/_apart.py`, `finish` | a SIGTERM leaves a search's program running | low | patch | `ends` raises `KeyboardInterrupt` inside `communicate`, and `finish` kills it on `TimeoutExpired` alone. `run` says that nothing is left. |
| adversarial | 8 | `lib.rs`, `screens` | an `AIROS_PASSWORD` that is no UTF-8 is changed and sent | low | patch | `to_string_lossy` puts U+FFFD in it, and that goes to the antenna. The Python ends with a `UnicodeEncodeError` (tried). `std::env::var(…).ok()` is shorter, and the form asks. |
| adversarial | 9 | `sections/live.rs`, `state` | Status stops reading with no line that says so | false | rejected | E03-REQ-122.14 asks for this: it ends its readings and says it once, in the notice. The muted rows and their age stay, as E03-REQ-120.3 has them. |
| adversarial | 10 | `status/groups.rs`, `link` | on airOS 6, "Link" may have no row | low | patch | `link_v6` gives `Own` with `count` of 1 or more; with none of `LINK_V6`'s fields in the status, `rows` is empty and the group is given. |
| adversarial | 11 | `ui/sheet.rs`, `in_sight` | the first ↓ shows nothing new | low | patch | At line 1 the mark takes the row of the only line that it counts: the last line in sight is the same as at 0. Every Status that does not fit has it. |
| adversarial | 12 | `ui/scroll.rs`, `before` | "↑ 1 lines before" | low | patch | It shows at line 1 alone, which goes with the one above. "↓ 1 more lines" of a list or a page is story 9's: deferred. |
| quick | 1 | `app/state/mod.rs`, `goes_on` | with `DEVICE`, a thread that cannot start leaves a blank screen | medium | patch | `tells` only says the error; `no_session`, which asks for a new start, comes with `Got::Over` or `Got::Gone` alone, and `Direct` ignores every key. Against E03-REQ-100.1. |
| quick | 2 | `app/state/mod.rs`, `disconnects` | after Ctrl+C, Status goes on as if it were open | medium | patch | Only `goes_out` calls `Section::leaves`. With a request that takes up to 12 s, "Still trying" shows behind "Disconnecting…". Against E03-REQ-137.2 and 138.2. |
| quick | 3 | `airos-tui-flows/src/session.rs`, `Reads::made` | a unit's `ValueError` is told as "Error", with no report | medium | patch | `from_unit` makes an `AirOS` of it. The Python's `_do` tells it as "Unexpected error", with the report, and so does the matrix's row of E03-REQ-122.14; `odd_ones` expected the code's. |
| quick | 4 | `status/groups.rs`, `taken` | "Wireless (the other end)" may be left with no row | low | patch | `status_groups` drops its empty groups before the link takes "Connection Time", and nothing looks after it. |
| quick | 5 | `sections/connect.rs`, `forgetting` | its title is not the Python's | low | patch | `ask_target` asks under "Connect"; E03-REQ-141 and the `ux-epic` ask for today's titles, and it is none of the nine differences. |
| edge-case | 1 | `sections/connect.rs`, `Direct` | as quick 1 | medium | patch | As quick 1. |
| edge-case | 2 | `app/state/keys.rs`, `key` | a key between a `Connect` and its first `Progress` goes to the list | medium | patch | `Top::Nothing` until that event is taken, 50 ms at most: Esc leaves the program and a repeated Enter starts the connection again, with its requests (INV-1). |
| edge-case | 3 | `app/state/mod.rs`, `App::new` | as adversarial 4 | low | patch | As adversarial 4. |
| edge-case | 4 | `status/groups.rs`, `groups` | as quick 4 | low | patch | As quick 4. |
| edge-case | 5 | `tests/_apart.py`, `result_of` and `ends` | a case that starts as the others are ended runs whole | low | patch | The child inherits the ignored SIGTERM, so `terminate` does nothing to it until it has its own handler, and nobody sends another one. |

After the patches, all of Verification passed on 2026-12-29: 558 Rust tests, no difference in any comparison, with the Python or with the binary of before, and the battery with 2,876 OK, none failed and none skipped. The walk of the first acceptance criterion went through by hand at 98×30 in Spanish, and at 60×18 in both languages.

Pushed to `rust-port` on 2026-12-29, with the maintainer's yes: `106270d`. CI's run 52459713430 is green in its five jobs, x86-64 and ARM, and the release's run 52459713401 builds and proves both targets, with no draft, as there was no tag. In both, and on both architectures, the six journeys are equal.

## Design Notes

- **A thin path first.** The steps before the last of `lib.rs` may be joined by a list with one row and a Status with one group, run by hand on the simulator, before the rest of each is built. Nothing of that stays that the clauses do not ask for.
- **`sections/` holds the real sections,** over `app` and `ui`; only `lib.rs` names it. `known` is what the run knows for connecting: the line's user and protocol, `AIROS_PASSWORD` and whether it was refused, the last address tried, the user of the last session, and the row that started the last connection. The owner (`antennas`) and its list share it by `Rc<RefCell<_>>`, and only it makes a `Connect`. It has no `Debug` (INV-4).
- **`DEVICE`** is a start section that draws nothing and whose `enter` gives its `Connect`: `App::new` enters what its owner starts with. The owner gives it once, and the list from then on.
- **What the App tells its owner:** `connected(&Connected)` at `End::Stay`, which sets the suggested user, makes `AIROS_PASSWORD` good again and puts the row back to the first; and `refused()`, from `What::Refused`. The flow sends that event when the password refused is the one that `Connect` came with, before it looks at its `Stop`: an Esc meanwhile does not hide it.
- **After a session the focus goes to the first row,** which is that antenna's: `Disconnect` wrote it first before its `Ended`. Where it could not, E03-REQ-117.3 asks for the first row too.
- **The panel comes with `What::Connected`,** and `End::Stay` enters its first section. `no_session()` always asks its owner for a new start, so the list reads `recent.json` again.
- **"Open" is the focus in the content** (the UX system, "What each section reads"). A Tab that takes the focus to the panel leaves the section as ← does, and one that brings it to the content enters it, but while a form stands in the content's place, which story 10 keeps. `Section::leaves` tells a section that it is no longer open.
- **`Section` gets, each with a default:** `leaves`; `boxed`, a box of its own over it, which the App treats as one of its boxes (the address, the forgetting); `signal`, for the bar; `sees`, the colors and whether the panel is hidden, at the end of each turn. `Gives` gets `Snapshot`, `Asked` and `Answered`. `Act` gets `Presses(KeyCode)`, which does what the frame does with that key (Program's rows are `c`, Tab and `?`), and `Tells(Notice)`.
- **The question of disconnecting is the App's,** a `Confirmation` under the notices and over all else. It goes if the session does.
- **`look.rs` runs the units on a status:** `status_groups`, `align_link` and the latency, from the status and what the `Snapshot` has. The thread calls it to check, and the interface to draw a `Reading` or a `Snapshot`: the same inputs, so what the thread let pass is drawn. A slip then ends Status's command by the way that Graphs has, with no way of its own. The interface keeps the last look that it could draw, for the whole session; a `Snapshot` that it cannot draw changes nothing and says nothing.
- **The last status that could be shown:** `Reads` keeps the newest status apart from the one before, and a command that ends with a `Bug` leaves the one before. `read_status` that ended so starts with a request the next time.
- **`sections/live.rs` is the state of a live section,** with no drawing, for story 14 too. It counts with the owner's `Clock`, as `tick`'s time is that of the turn before:

  ```rust
  /// What is said over the data, and whether they are old. `asked` is the data's own time.
  fn now(&self, now: f64) -> State  // Fresh | Old | Silent(seconds) | Said(text) | Denied
  ```

  Not open, or its readings ended: `Old`. `Denied` after a refusal. The box open: `Old` once 3 s passed, with no line. Then, from the last answer of any kind or the entry: 3 s or more, `Silent`; an answer that was an error, `Said`; no answer (`Error::Io`), `Silent` with 1 at least. Else `Fresh`, or `Old` until the first answer if the data were asked 3 s before the entry.
- **`ui/sheet.rs` knows nothing of an antenna** (AD-54): groups of rows, each a label and a value, a meter or a warning, with an age for the first heading, a line over them, and muted or not. It lays itself out for the width at each drawing. The 70 columns are the content's, with or without the scroll mark, so that scrolling does not change the layout. `status/groups.rs` makes the groups by `RowName` and `GroupName`, never by a label.
- **The keys row of the list** says "exit" for Esc and "connect" on a device: the Python's "Exit" and "Connect" in lower case, as the row writes every key. They need no new text.
- **A journey** is a case of its own, `Journey(name, args, steps, airos, password)`, each step as C21 has it. `_apart.verdict` runs the searches at once, and then the journeys one by one; both programs of one run at the same time, each in its namespace, with tmux's socket and the Data folder in the case's folder.
- **Where a step ends.** The Rust goes on reading Status each second, so a cut at any time could leave a read on the wrong side. In a step that names `status_every_second`, the script waits for one more of those reads, cuts right after it and sends the next keys at once: the next read is 1 s away.
- **Taking out the differences,** in C21's order: `password_again_login`, `password_again_request`, `daily_check`, then the Rust's status reads that are more than the Python's, whose mean time must be 1 s within 20 %. What is left must be equal, and a named one that is not there is a difference.
- **Whose keys:** a `--rust` command whose first word is a Python has the Python's keys and no named difference.
- **Nothing left behind:** tmux's server is ended by `kill-server` in a `finally`, also at Ctrl+C, and each wait has `PATIENCE`.

## Verification

Never two `cargo` at once; debug builds only; each test run under `timeout`; temporary files in `/var/tmp/e03s11-build/`, deleted at the end. The implementer runs the first five; the orchestrator the rest, one at a time, on the charger, with the free space looked at before, and editing nothing meanwhile. No commit, push, `sudo` or `apt`.

**Commands** (in `rust/` unless said):
- `cargo test -p airos-tui-flows --locked`; `cargo test -p airos-tui --locked` -- passes
- `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings` -- clean
- `cargo build -p airos-tui --locked` -- builds
- `python3 tests/compare_journals.py` (from the root) -- six journeys and every search equal, exit 0
- `AIROS_SIM=rust python3 tests/test_compare_journals.py` (from the root) -- passes
- `cargo test --workspace --locked` -- passes
- `python3 rust/crates/airos-tui-sim/tests/golden/capture.py --check`; `python3 tests/compare_sims.py` (from the root) -- exit 0
- with `AIROS_TUI_BIN=$PWD/rust/target/debug/airos-tui`: `python3 tests/test_neighbors_netns.py`, `tests/test_networks_netns.py`, `tests/compare_programs.py`, `tests/compare_random.py` -- exit 0
- `python3 tests/compare_random.py --rust /var/tmp/e03s11-build/airos-tui-before --rust rust/target/debug/airos-tui` -- no difference
- `python3 -u tests/run.py --e2e` -- passes, once at the end

**Manual checks:**
- In a terminal, on the simulator: the walk of the first acceptance criterion, in both languages, and at 60×18.
- `docs/design.md` has the ticket's nine differences, and no other of this story.
