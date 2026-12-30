---
title: 'The connection list searches the network'
type: feature
ticket: '12'
created: '2026-12-29'
status: done
baseline_revision: '769d66ea5afc68e34ba2f76d12bc49e4f902c1fb'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-the-connection-list-searches-the-network.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/ux-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/mockups/screens.txt, _bmad-output/initiative-rust-port/ux-system-rust-port/DESIGN.md, airos_tui/screens/discovery.py, airos_tui/cli.py, airos_tui/device/discovery.py, rust/crates/airos-tui-io/src/active.rs, rust/crates/airos-tui-io/src/discovery.rs, rust/airos-tui/src/app/section.rs, rust/airos-tui/src/discover.rs, rust/airos-tui/src/lib.rs, rust/airos-tui/src/sections/antennas.rs, rust/airos-tui/src/sections/connect.rs, rust/airos-tui/src/sections/known.rs, rust/airos-tui/src/ui/list.rs, rust/airos-tui/src/ui/notice.rs, rust/airos-tui/src/ui/progress.rs, tests/compare_journals.py, tests/_apart.py, docs/design.md, rust/RULES.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E03-REQ-14, E03-REQ-78, E03-REQ-101, E03-REQ-102, E03-REQ-103, E03-REQ-104, E03-REQ-105, E03-REQ-106, E03-REQ-107, E03-REQ-137, E03-REQ-140, E03-REQ-141, E03-REQ-142, E03-REQ-143, E03-REQ-144, E03-REQ-145, E03-REQ-146, E03-REQ-147, E03-REQ-148, E03-REQ-150; INV-1, INV-3, INV-7, INV-8, INV-9

**Problem:** The list before connecting speaks of searching and does not search. Only `--discover` and `--active-scan` find an antenna, and nothing compares what the Python's searches send from its screens.

**Approach:** The list searches the network, an address or a range, and each address's web, on a thread of its own, with the units and the searches that the command line has. It keeps what it finds, shows each device's data and connects to the one chosen. Two more journeys prove it against the Python.

## Boundaries & Constraints

**Always:** INV-1 — each search sends what the Python's sends for the same place and ports. INV-3 — tests on 127.0.0.160 to 127.0.0.199, or in a namespace; a test of "your networks" outside one uses made-up answers and opens no socket. INV-7 — no `unsafe`, clippy clean, no circle, no file of `src/` over 600 lines, no function over 100. INV-8 — nothing sent until the user chooses a search or an antenna. INV-9 — every text through `tr()`, the Python's msgid where it has one. The ticket's clauses are the rules, and each input of its Verification table is a case.

**Never:** a change in `airos_tui/`, `airos_simulator/` or `rust/units/`; what `--discover` and `--active-scan` print, send or exit with; story 11's connecting, forms and six journeys; the search from this computer in Tools, `→` and "You are connected to this device." (3.15); CDP and LLDP in the screens; the first setup (E08); README.md and the release's notes (3.16); a package that `rust/Cargo.lock` does not have; a difference with the Python beyond the ticket's nine; a push without the maintainer's yes right before it.

## I/O & Edge-Case Matrix

"Made up": the real list on a network of the test, which gives the addresses, the names and the answers. "Real": on 127.0.0.x, with the simulator, a web or an answerer of the test. "Drawn": `TestBackend` at three sizes, in both languages and both sets of colors.

| ID | Scenario | Expected Output / Behavior | Kept by (`rust/airos-tui/tests/` unless said) |
|----|----------|---------------------------|---------|
| E03-REQ-101.1, INV-8 | The list with no key, then ↑↓ | the ticket's rows; nothing sent | Drawn, `list.rs`; `opens.rs` |
| E03-REQ-101.2 to 101.4, 104 to 104.5 | Each way to start a search, each `--target`, each form of a place | asked where the ticket says; what a box starts with | Made up, `searching.rs` |
| E03-REQ-104.6 to 104.8, 104.17, 104.19 | A place that is refused: typed, of `--target`, of "Search again" | the reason beside the field, or in a notice; nothing sent; the rest as it was | Made up, `searching.rs` |
| E03-REQ-14, 101.5, 102 to 102.3 | Esc with a name, a web or nobody that answers, and another search at once | the list in 0.5 s; what answered, or the list as it was; nothing sent after it; the next search whole | Made up and Real, `searching.rs` |
| E03-REQ-102.4 | A search that fails or panics | its notice; what was found stays; the keys go on | Made up, `searching.rs` |
| E03-REQ-103 to 103.4 | Every key in a search, and in the turn in which it ends; Ctrl+C | only Esc, `?`, `c` and Ctrl+C act; exit 0 | Made up, `searching.rs`; `opens.rs` |
| E03-REQ-101, 101.6, 101.7, 101.19, 104.13, 104.18 | Both progresses | the text, the seconds left or the meter, whole and in sight; 3 s | Drawn, `searching.rs` |
| E03-REQ-101.8 to 101.18, 104.14 | What each search leaves, on a clock, after a connection and a session | the group, its heading, its age, its rows, its help line, its focus | Made up and Drawn, `found.rs` |
| E03-REQ-137 to 137.7, 105 to 105.4 | Nobody; no IPv4 | the sentence, the reasons, the hint, `NO_IPV4`; the first sentence alone in a small window; all of it in `?` | Drawn, `found.rs`; Real in a namespace, `searching.rs` |
| E03-REQ-104.9 to 104.12, 104.15, 104.16 | The active search's form, and its notice | the ticket's starts and reasons; one notice, or none | Made up, `searching.rs`; Drawn |
| E03-REQ-106 to 107.2 | Each kind of device's data; "Connect" and "Back" | the Python's rows and notes, or the new note with no "Connect"; its IP or its URL; `-u`'s user or none | Drawn and Made up, `found.rs` |
| E03-REQ-140 to 140.2 | Rows that do not fit | no version, then no mode, then the name cut; whole in the help line | Drawn, `found.rs` |
| E03-REQ-78, 141 to 143, INV-9 | Every screen of this story; the catalog | whole, scrolled or cut; the seven new texts, and no entry that nothing uses | Drawn; `catalog.rs` |
| E03-REQ-101.4, INV-1 | The same places through the command line and the screens | the same datagrams and requests | Real, `searching.rs` |
| E03-REQ-144 to 148.5 | The two journeys; a search's step with nothing sent | equal, with the ticket's named differences; exit 2 | `tests/compare_journals.py`, `tests/test_compare_journals.py` |
| E03-REQ-150, 150.3 | What is written | the nine differences, and no sentence that says the opposite | Review |

</frozen-after-approval>

## Code Map

Read on 2026-12-29 at `769d66e`. Paths are of `rust/airos-tui/src/` unless said.

**The searches**
- `rust/crates/airos-tui-io/src/discovery.rs`, `discover` -- `ask` calls `resolver::resolve` for each destination and sends with no look at `stop`. Its callers: `lib.rs` (`answer`), `airos-tui-io/tests/{discovery,searches}.rs`.
- `rust/crates/airos-tui-io/src/active.rs`, `scan` -- it serves as it is: `progress(done, total, again)`, `Found` and `OldTls` shared while it runs, the stop looked at before each connection. With no address it calls `progress(0, 0, false)` and ends.
- `rust/crates/airos-tui-io/src/interfaces.rs` -- `read_ipv4` gives none where the addresses cannot be read: that is not "no IPv4".
- `discover.rs` -- private there, for both: `NOBODY_HINT`, `NO_IPV4`, `no_address_for`, `active_plan`, the text of `note_old_tls`. `ACTIVE_HINT` stays, as it names `--active-scan`.
- `device-discovery`'s units: `target_problem`, `scan_ranges` and `on_loopback` take the resolver. An error whose class they do not catch comes back as it is, so a resolver that refuses names with a class of its own tells "a name" from "refused". `discovery_line(d, marked)`, `setup_warning`, `setup_legend`, `format_discovered` (rows, an empty line, then the notes: the one of the setup first), `merge_active`, `airos_only`, `discovery_host`, `parse_ports`.

**The interface**
- `app/state/keys.rs` -- `Act::Searches(closure)` runs it once no session is there: at once from the list. `app/state/mod.rs`, `settles` calls `Section::tick` each turn, 50 ms at most. `App::has_opened` and `run.rs`, `drops` are how the keys typed before a box go away.
- `app/state/came.rs` -- `no_session` asks the owner for a new `Start` after each connection: what was found must live beside `Known`. `Known::way` says which row has the focus again.
- `sections/connect.rs` (371 lines) -- `Start`, `Does`, `Over`; `typed` goes back to the list for an empty address (E03-REQ-99.12, replaced now).
- `sections/status/mod.rs`, `age` -- E03-REQ-120.6's words, to reuse.
- `ui/list.rs` (464 lines) -- groups of rows alone; `draw_with_help`, `window` keeps the focused row in sight. `ui/form/mod.rs` -- `set_problems` puts a reason beside a field that stays as typed; `Field::with_check` at each key and on "Accept", for every field.
- `ui/notice.rs` -- `Confirmation` has the scroll, "Enter goes down first" and the buttons of a found device's page, but draws in a box, and says "cancel" for Esc.
- `ui/text.rs`, `wrap` -- it keeps the spaces that start a line, and hangs nothing under a bullet.

**Tests**
- `tests/real/mod.rs`, `Line` -- the real sections with a command line of the test: it needs `--target`, `--ports` and the network. `tests/stage/mod.rs` -- `Hours`, `Bench::until`, `presses`. `airos-tui-io/tests/common/mod.rs` -- `outside`, `ip`, `simulator`. `tests/opens.rs` -- `sent()` counts what left a namespace. `airos-tui-testing`, `python` -- the Python's functions beside the Rust's.
- `tests/compare_journals.py` -- `Step`, `Journey`, `in_step`, `went`. `("call", {"name": "serve_discovery", "args": [ip, 10001]})` in a step's `before` makes the simulator answer there; then `("state", {"cfg": {"running": {"discovery.status": "disabled"}}})` makes it hear and not answer.

## Tasks & Acceptance

**Execution:** each step ends with its tests passing.
- [x] (orchestrator) a copy of the baseline's debug binary, out of the repository -- "Must not change"
- [x] `rust/crates/airos-tui-io/src/discovery.rs`, its `tests/{discovery,searches}.rs`, `lib.rs` -- `discover` takes the resolver, and looks at its stop after each name -- E03-REQ-102.2
- [x] new `searches.rs`, `discover.rs`, `lib.rs` (its map) -- what the command line and the list share; `--discover` says the same -- E03-REQ-105, 104.16
- [x] `ui/{text,list,notice}.rs`, `tests/{widgets,boxes}.rs` -- the hanging bullet; a text whose parts go or are cut; a group of text or of progress in a list; a notice drawn as a page -- E03-REQ-101.7, 101.13, 106.1 to 106.7, 137.5, 137.7, 140 to 140.2
- [x] `app/section.rs`, `app/state/{mod,came}.rs`, `tests/{app,stage/mod}.rs` -- a section says that something came by itself, with a notice or none, and the keys typed before go -- E03-REQ-102.4, 103.3
- [x] new `sections/searching.rs`, `sections/found.rs`; `sections/{mod,known,antennas,connect}.rs`, `lib.rs`, `tests/real/mod.rs`, new `tests/{searching,found}.rs`, `tests/{list,opens}.rs` -- the searches, what they found, and the list with them -- E03-REQ-14, 101 to 107.2, 137 to 137.6
- [x] `rust/crates/airos-tui-catalog/locales/es.json` -- the seven new texts -- E03-REQ-142, 142.2
- [x] `tests/compare_journals.py`, `tests/test_compare_journals.py` -- the two journeys; what a search's step must have sent -- E03-REQ-144 to 148.5
- [x] `docs/design.md`, the doc comments of `rust/airos-tui` -- the nine differences, the map, the journeys -- E03-REQ-150, 150.3
- [x] (orchestrator) in a scratch clone, one planted fault at a time in each new rule: each one alone fails a test

**Acceptance Criteria:**
- E03-REQ-101: WHEN the user searches from the list at `--target` on the simulator, the program shall find the antenna, show its data, connect, and still have it among the ones found after disconnecting.
- E03-REQ-148: WHEN `tests/compare_journals.py` runs, it shall find its eight journeys equal, but for C21's named differences.
- Must not change: WHEN the story ends, `git diff` shall show nothing in `airos_tui/`, `airos_simulator/` or `rust/units/`, and the searches with no screen shall do what the baseline's binary does.

## Implementation Notes

- 2026-12-29. `ui/list.rs` and `sections/connect.rs` are folders now, for the 600 lines of `tests/modules.rs`: `ui/list/{mod,drawn}.rs`, `sections/connect/{mod,places,rows}.rs`. New, `ui/still.rs`: what a group has in the place of its rows. New for the tests, `tests/net/` (a network of the test) and `tests/looking/` (its user).
- The catalog has eight new texts: the seven of the ticket's Notes, and "Found on your network: {count} · {age}", of the `ux-epic`'s table.
- The list reads `recent.json` each time that it is made again.
- After a first search whose place was refused, an active search names its own place alone (the maintainer, 2026-12-29).
- Verification, 2026-12-29, one at a time: the workspace's tests, clippy and fmt; `compare_journals.py`, 20 cases, 0 differ; `test_compare_journals.py`; both suites in namespaces; `compare_programs.py`, 100 cases; `capture.py --check`; `compare_sims.py`; `compare_random.py`, 270 seeds against the Python and 270 against the baseline's binary, 0 differ. The battery: 2890 OK and 6 FAIL, all of the e2e group `small`, of the Python: the Wi-Fi had gone away and the computer had no IPv4 address, which that group needs. With it back, the group passes alone; the whole battery was not run again. After all that, only a test, a sentence of `docs/design.md` and planning documents changed; that test and clippy pass.
- By hand, in a tmux inside a namespace: the first acceptance criterion in both languages, at 98×30 and 60×18.
- Faults: 75 planted, one at a time. 69 failed a test at once. Four showed a gap of the tests, which was closed, and fail now: the seconds rounded down, Esc in the turn in which a name is refused, the mark cut with a name, and a reason that is not under its field. Two change nothing that can be seen: a stopped search that says that it is whole, which nobody hears, and Enter in the box of a place, which accepts in any box of one value.

## Plan Change Log

## Review Triage Log

| # | Lens | Finding | Verdict | Route | Evidence |
| --- | --- | --- | --- | --- | --- |
| 1 | quick | `searching.rs`, `discovers`: the seconds go on while a name resolves again | low | rejected | True of a resolver that is slow each time. `discover` counts its 3 s from the same moment, as the Python's, so what is shown is when it ends; "3 s left" until the first datagram would then jump to its end. |
| 2 | quick | `searching.rs`, `discovers`: no IPv4 is not looked at again as it ends | medium | patch | `discovery_screen` works out `alone` after every `_scan`: with the address gone meanwhile it says `NO_IPV4`, and the list gave the reasons (E03-REQ-105). |
| 3 | quick | `connect/mod.rs`, `lists`: an error of a unit leaves no group, and `tick` then names "Other ways" | low | rejected | The units fail only on a device whose fields have another type, and `parse_discovery` and `active_entry` give none. No user can meet it, and the fix is one more branch. |
| 4 | quick | `tests/searching.rs`, `an_old_tls_is_told`: the "antenna" is none | low | patch | It answers 404 to both pages, so `airos` is empty and it is not in the list: the table's "beside an antenna" was not tested. |
| 5 | quick | No search of the interface with `--timeout` (E03-REQ-101.19) | low | patch | The option never gets to `sections`, so it holds today; no test would see it change. |
| 6 | quick | No Esc in the interface while a later look at the name holds (E03-REQ-102.1) | low | patch | `MadeUp::discover` does not resolve; only `airos-tui-io` had the case, with no list. |
| 7 | quick | `esc_waits_for_no_name`: the second search is over as the first name resolves | low | patch | `searches_at` waits for its end before `gate.opens()`; the table says "still open". |
| 8 | quick | `esc_ends_the_connections`: not at once, only 64 addresses, nothing found before | low | patch | 0.9 s go by after Esc, and it stops at `WORKERS` connections of a /24. |
| 9 | quick | `only_some_keys_act_during_a_search`: the help is never open as a search ends | low | patch | It is closed before; its comment says otherwise. |
| 10 | quick | `tests/opens.rs`: Ctrl+C's test names E03-REQ-103.4 | low | patch | It is E03-REQ-103.2; 103.4 is the keys row. |
| 11 | own | Nothing tests `NO_IPV4` after an active search with nobody | low | patch | `scans` works it out for the last place, as the Python; `a_computer_with_no_address` finds a device there, so that text is not in sight. |

Pushed to `rust-port` on 2026-12-29, with the maintainer's yes: `7e092dc`. CI's run 52648566386 is green in its five jobs, with the e2e group `small` among them, and the release's run 52648566331 builds and proves both targets, with no draft, as there was no tag. In both, and on both architectures, the eight journeys are equal.

## Design Notes

- **What a search asks with is a trait,** so that a test gives names, addresses and answers with no socket. Each method has the computer's by default, and a test changes one:

  ```rust
  pub trait Network: Send + Sync {
      fn interfaces(&self) -> Option<Vec<Interface>> { read_ipv4() }
      fn resolve(&self, name: &str) -> Result<Ipv4Addr, String> { resolve(name) }
      fn discover(&self, place: &str, found: &Found, stop: &Stop, clock: &dyn Clock) -> Result<(), Error> { … }
      fn scan(&self, search: Search, addresses: Vec<String>, progress: …) -> Result<(), Error> { … }
  }
  ```
- **A search under way** (`searching.rs`) has its `Stop`, its `Found`, its `OldTls` and a channel: its thread checks the place, says when it starts to ask, each round, and how it ended (over, refused, no IPv4, failed, panicked). `Start::tick` takes that. Dropping it sets its `Stop`.
- **Esc waits for nobody:** it sets the stop and takes at once what `Found` has. The thread ends by itself, and nobody hears it. The next search has a stop and lists of its own.
- **What needs no name is told at once,** on the main thread and with no progress: a range that is refused, bad ports, no IPv4. A resolver that refuses every name says which places those are. So the box of an address and both fields of the active search have a `with_check`, and both reasons of that form show at once. Any name goes to the thread. The form waits behind the progress, and a name that is refused brings it back with `set_problems`.
- **What was found** (`found.rs`) lives in an `Rc<RefCell<_>>` that `Antennas` shares with each `Start`, as `Known`: the devices, the place, the active search's, its ports, whether there was no IPv4, and when. It changes only as a search ends, so a device's place in it is the row that `Way` remembers. After an active search, no IPv4 is looked at again, as the Python does.
- **"Nobody answered" is no airOS device:** Esc after a UniFi alone leaves the list as it was.
- **The progress has the Python's title as its heading,** "Discovery" or "Active search", as the other groups have one: it needs no new text. While it runs, no row has the focus, the help line is empty, and the list scrolls to the progress.
- **One text with parts** serves the heading (`{where}` is cut) and a found device's row (the version goes, then the mode, then the name is cut). The row's parts come from the device, and a test sees that together they are `discovery_line`'s.
- **A small window:** the list takes the whole text of a group, or its first sentence, when it is drawn, as only then it knows its rows.
- **A device with no first setup:** its page has `format_discovered`'s rows, then the new note. Of the unit's notes it keeps the one of no usable IP alone.
- **A step that searches** says which kind of entry it must have, datagrams or requests. The script looks at both journals before it compares.

## Verification

Never two `cargo` at once; debug builds only; each test run under `timeout`; temporary files in a folder of `/var/tmp`, deleted at the end. The implementer runs the first five; the orchestrator the rest, one at a time, on the charger, and editing nothing meanwhile. No commit, push, `sudo` or `apt`.

**Commands** (in `rust/` unless said):
- `cargo test -p airos-tui-io --locked`; `cargo test -p airos-tui --locked` -- passes
- `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings` -- clean
- `cargo build -p airos-tui --locked` -- builds
- `python3 tests/compare_journals.py` (from the root) -- eight journeys and every search equal, exit 0
- `AIROS_SIM=rust python3 tests/test_compare_journals.py` (from the root) -- passes
- `cargo test --workspace --locked` -- passes
- `python3 rust/crates/airos-tui-sim/tests/golden/capture.py --check`; `python3 tests/compare_sims.py` (from the root) -- exit 0
- with `AIROS_TUI_BIN=$PWD/rust/target/debug/airos-tui`: `python3 tests/test_neighbors_netns.py`, `tests/test_networks_netns.py`, `tests/compare_programs.py`, `tests/compare_random.py` -- exit 0
- `python3 tests/compare_random.py --rust <the baseline's binary> --rust rust/target/debug/airos-tui` -- no difference
- `python3 -u tests/run.py --e2e` -- passes, once at the end

**Manual checks:**
- In a terminal, on the simulator: the first acceptance criterion, in both languages, and at 60×18.
