---
title: "Read-only connection: epic technical design"
template: arch-epic
version: 1.0.0
status: final
created: "2026-12-20"
updated: "2026-12-20"
sources: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/epic-read-only-connection.md, _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, _bmad-output/initiative-rust-port/prd-rust-port/prd-rust-port.md, _bmad-output/initiative-rust-port/ux-system-rust-port/ux-system-rust-port.md, _bmad-output/initiative-rust-port/ux-system-rust-port/EXPERIENCE.md, _bmad-output/initiative-rust-port/ux-system-rust-port/DESIGN.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery-retrospective.md, AGENTS.md, airos_tui/cli.py, airos_tui/device/, airos_tui/screens/, tests/bench/bench.py, tests/emu/emu6.py, rust/airos-tui/tests/modules.rs]
companions: [contract.yaml]
---

# Read-only connection: epic technical design

## Table of Contents

- [Context and inherited spine](#context-and-inherited-spine): what binds this epic; what was measured for it
- [Codebase grounding](#codebase-grounding): the eleven modules, the client, how the Python reads live, what waits in the Rust code
- [Story seam contracts](#story-seam-contracts): C16 to C22, and what changes in C8, C9, C10, C11, C12, C14 and C15; [contract.yaml](contract.yaml)
- [Data schema and migrations](#data-schema-and-migrations): the one new file
- [Component and state flows](#component-and-state-flows): crates, threads, connecting, a live section, proof lanes, build order
- [Invariants and decisions](#invariants-and-decisions): AD-46 to AD-61, and the bounds and invariants they touch
- [Stack](#stack): ratatui
- [Spine impact and deferred](#spine-impact-and-deferred): amendments, differences with the Python, the epic's questions settled, what waits
- [Open questions](#open-questions)

## Context and inherited spine

This design serves the epic [Read-only connection](../epic-read-only-connection.md) (E03): the first interface (CAP-3), the connection (CAP-4) and every screen that only reads (CAP-5). It moves **Memory (OKR-2)** and **Live CPU (OKR-3)**. The epic has no requirements yet: the product owner writes them from this design. The [UX system](../../../ux-system-rust-port/ux-system-rust-port.md) says how the screens look and behave, and this design does not repeat it.

**Binding decisions**, read-only: one module, one unit (AD-1); the code lives in the unit crates (AD-2); errors keep their text (AD-5); recordings never reach a network (AD-8); Python's order, text and numbers (AD-9); no async runtime (AD-10); flows hold every sequence of requests (AD-11); the journal proves INV-1 (AD-12); ratatui on crossterm (AD-15); a panic ends in a report (AD-18); from E02, how a unit with `Config` is recorded (AD-36), live tests for what gate does not see (AD-37), one transport (AD-38), TLS toward an antenna (AD-39), the unit decides and `airos-tui-io` asks (AD-41), the journal comparison (AD-43), the binary's own code (AD-44).

F1 to F35 are findings of [E02's retrospective](../../epic-binary-and-discovery/epic-binary-and-discovery-retrospective.md#findings).

**Measured for this design** on 2026-12-20, on the uConsole, on battery. The antenna's web is the firmware's own, in `emu6`, in network namespaces with only their loopback. Nothing was committed.

| Question | Result |
|---|---|
| Can `emu6` serve airOS 6.3.26 over plain HTTP? (OQ-7) | **Yes**, with the two `$SERVER["socket"]` blocks left out of its `lighttpd.conf`. The Python logs in and reads the status, the configuration, the board and test mode there. The Rust search finds it at `http://127.0.0.1`. |
| Which TLS does airOS 6.3.26 speak? (OQ-8) | **TLS 1.2 with `ECDHE-RSA-AES256-GCM-SHA384`**, when offered only what rustls has. It refuses TLS 1.3. The Rust search finds it at `https://127.0.0.1` and reads its web. The [PRD](../../../prd-rust-port/prd-rust-port.md#scope-and-non-goals) left airOS 6 over HTTPS out because "its web only speaks TLS 1.0"; for 6.3.26 that is not so. |
| What does the interface alone take? | A probe with ratatui 0.30.2 redraws 96×28 changing cells in a 98×30 tmux window every 800 ms, with AD-20's profile: 0.56 % of one core and 2.3 MB at its peak, in a binary of 0.5 MB. |
| What does looking for a key every 50 ms add? | 0.56 % becomes 0.63 % of one core. |
| Does ratatui's own start fit AD-18? | **No.** `ratatui::init` installs a panic hook that leaves the screen at any panic, also at one that `catch_unwind` catches (`src/init.rs` of 0.30.2). |
| What does ratatui do with a control character? | It does not draw it: `Buffer::set_stringn` skips every grapheme that holds one (ratatui-core 0.1.2). |
| Does ratatui bring a second copy of a crate we have? | No: `signal-hook` 0.3.18 and `rustix` 1.1.6 are those of `rust/Cargo.lock`. |

**Key results.** The probe is a floor: it has no antenna, no TLS and no program code. A 0.x below Passable does not hold this epic; the maintainer decides at 3.0.0 (OQ-1). Each airView window is graded apart; the graphs are only reported.

| Key result | Passable | Good | Excellent | Early reading |
|---|---|---|---|---|
| Memory (OKR-2) | ≤ 15 MB | ≤ 8 MB | ≤ 4 MB | 2.3 MB |
| Live CPU (OKR-3), each airView window | ≤ 7.4 % of one core | ≤ 2.9 % | ≤ 1.5 % | 0.63 % |

## Codebase grounding

**The eleven units**, in the order in which they can be gated. Lines are counted as gate does; the budget is 3 times those plus 50. "`Config`" marks a unit that takes one, which AD-36 records from a `domain`, never with `--from-tests`.

| Step | Unit | Lines | Budget | `Config` | What does not cross the bridge, and where it goes |
|---|---|---|---|---|---|
| 1 | `device-templates` | 362 | 1,136 | | The two constants: `bridge` refuses a module with no function, so story 3 adds two that give their data, and a few lines |
| 1 | `device-graphs` | 150 | 500 | | The classes `ChartData` and `LinkGraphs`, and `chart_lines`, which takes one: live test (AD-57) |
| 1 | `device-firmware` | 283 | 899 | yes | `update_answer`, `check_update_here`, `fetch_text`, `fetch_license`, `firmware_file`, `file_md5`, `firmware_size`, `download_firmware`: they stay in Python, with the private ones that they use; E08's `airos-tui-io` |
| 1 | `device-system` | 461 | 1,433 | yes | Only its constants. It reads no clock: `plan_date` writes the date that it is given |
| 1 | `device-wireless` | 1,032 | 3,146 | yes | `wireless_save` and `plan_wireless`, which give or copy a `Config`: `--keep`, and a live test |
| 2 | `device-netmode` | 372 | 1,166 | yes | `netmode_template`, `switch_netmode`, `restore_network`, `_renumber` and `plan_mgmt_vlan`, which give, copy or change a `Config`: `--keep`, and a live test |
| 2 | `device-airview` | 439 | 1,367 | | The classes `AirviewData` and `AirviewSession`, and `freq_axis`, `waveform_lines`, `waterfall_lines`, `noise_lines` and `airview_text`, which take one: live test (AD-57) |
| 2 | `device-tools` | 352 | 1,106 | | — |
| 3 | `device-services` | 364 | 1,142 | yes | `network_back`, `plan_discovery` and `plan_ssh_keys`, which give or copy a `Config`: `--keep`, and a live test |
| 4 | `device-status` | 482 | 1,496 | yes | — |
| 5 | `device-stations` | 107 | 371 | | — |

**The client** ([client.py](../../../../../airos_tui/device/client.py)). Of the methods of `AirOS`, E02 ported `__init__`, `base`, `_raw`, `_detect_scheme` and `probe`. The rest:

| Group | Methods | Epic |
|---|---|---|
| Login and the request with a session | `_session_lost`, `_req`, `connect`, `set_firmware`, `login`, `_login_api`, `public_info`, `_login_page`, `v6_first_login_info` (whether it waits, here), `_login_cgi`, `_has_session_cookie`, `_ms`; the module's `reachable` | E03 |
| What every screen reads | `status`, `get_config`, `board_info`, `regdomain`, `device_limits`, `test_mode_info`, `warnings`, `full_version` | E03 |
| The web's tools | `airview_data`, `site_survey`, `device_discovery`, `ip_scan`, `ping_once`, `traceroute_hop`, `speed_test` | E03 |
| Writing, test mode, following the antenna, kicking | 14 methods, `ping` and `status_at` among them | E04 |
| Wireless; Network; Services and System | 2; 6, `_get_text` among them; 6 | E05; E06; E07 |
| Maintenance and first setup | 18 methods, `fw_update_check` among them | E08 |

**How the Python reads, live** ([ui.py](../../../../../airos_tui/screens/ui.py), `watch`):

- The program reads and draws on one thread. A key pressed while it reads waits for the answer.
- Alignment waits 1 s after each read ends. Graphs reads each second from its first read; a late read goes at once. airView waits 800 ms after each read ends, or 400 ms when nothing was new.
- Status, Graphs, Alignment, airView and the speed test show a failed read in place, and go on. Ping and traceroute end at their first failure. The site survey reads every 0.5 s after each read ends, for 60 s at most, and ends at the third failure in a row.
- The speed test sends its three pings from another thread. `_lock` puts them between the other requests.
- After connecting, a refused login again is a notice, "Access denied". A live screen shows it in place, and its next read logs in again. The Python never asks for the password again.
- After the login, a failed read of the status or of the configuration ends the program with "Error: …" and status 1 (`_run`). A failed read of the limits leaves none; one of test mode is a notice; one of `/api/warnings` says nothing.
- airView keeps one `AirviewSession` for its four views. Its menu between two views reads nothing.
- A signal ends the program at once: SIGHUP and SIGTERM with 128 plus their number, a SIGINT with 0. Neither writes `recent.json` again.

**What waits in the Rust code:**

- `airos.rs` has 396 lines and no login. `raw` takes `&self`; `probe` takes `&mut self`.
- `airos-tui-io` has a struct `Session`, the cookies and the token. The PRD's `Session` is another thing: the whole connection.
- `Clock` reaches only the active search (F7). `stop_at_ctrl_c` serves one search for each process (F8). `active::scan` gives no progress, and `recent.rs` cannot forget the recent devices.
- `core-config` has 756 lines of 785 (F9). `fmt_g` lives in `device-limits`; of the eleven modules only `wireless` uses `:g`, and it already depends on `device-limits`.
- `device-limits`' `DeviceLimits` takes a function that asks the antenna for a country's channels, and calls it only when a limit needs them.
- `rust/airos-tui/tests/modules.rs` checks that no crate has a circle, and refuses a module in a subfolder of `src/`. Clippy denies a function of more than 100 lines in `airos-tui` and `airos-tui-io`; `airos-tui-sim` has three (`cli.rs`'s `parser` and `run`, `Device::new`).

## Story seam contracts

[contract.yaml](contract.yaml) is the canonical form. Numbers go on from E02's C15.

| Contract | What it fixes | Consumed by |
|---|---|---|
| **C16 — Session** | What a connection holds, how it starts, in the Python's order, and how it ends | E04 to E08 |
| **C17 — `Prompt`** | What a flow may ask, and what each answer means | Every flow; the interface; tests |
| **C18 — Live readings** | One read, its time, its failure, the next one, the end | Status, Graphs, Alignment, airView, the site survey, the tools; E04's test box |
| **C19 — Interface and session thread** | The commands one way, the events the other; which section sends which | Every section, from E03 to E08 |
| **C20 — The Data folder** | `settings.json`, and forgetting the recent devices | The interface |
| **C21 — Journeys** | How C12's script drives both interfaces and compares them | E03 to E09 |
| **C22 — `bench.py`'s steps** | The screens it goes through, and their markers | Each 0.x |
| **C8, C9, C10, C11, C14, C15, amended** | A body past its limit; `AirOS`'s new methods; which `Auth` it is; the searches' `Clock` and progress; the interface's options and exit codes; the eleven modules' `_names` | E04 to E08 |

C21 is what this epic adds to C12.

## Data schema and migrations

One new file, `settings.json`, in the Data folder: `{"colors": "dark"}` (C20). It has no version and needs no migration. The Python version neither reads nor deletes it, so both programs go on sharing the folder (INV-5). Deleting it goes back to the dark colors.

## Component and state flows

**Crates.** Bold ones are new in this epic.

```mermaid
flowchart BT
  U["the eleven units, on those of E02"]
  IO["airos-tui-io: AirOS with its login, reads and tools; searches; Data folder"] --> U
  FL["<b>airos-tui-flows</b>: Session, Prompt, connecting, live readings, tools, checks of a field"] --> IO
  UI["airos-tui: command line; <b>ui</b>: terminal, theme, glyphs, widgets, sections"] --> FL
  UI --> CAT["airos-tui-catalog"]
  FL -.->|dev-dependency| SIM["airos-tui-sim"]
```

**Threads** (AD-50). The interface never waits for an antenna. Only the session's thread, and a helper thread of its command, talk to it:

```mermaid
sequenceDiagram
  participant K as keyboard
  participant U as interface (main thread)
  participant S as session's thread
  participant A as antenna
  U->>S: command 7: enter Alignment
  loop each reading, at its web's rate
    S->>A: GET /status.cgi
    A-->>S: status, or nothing in time
    S-->>U: event 7: a reading, or a failure, with its time
    U->>U: draw what changed
  end
  K->>U: Esc
  U->>U: back to the panel, at once
  U->>S: set the stop flag of command 7
  Note over S: ends its request, starts no other
  S-->>U: event 7: ended
  Note over U: events of a command already left are dropped, but for its snapshot and its end
```

**Connecting**, in the Python's order of requests (C16):

```mermaid
stateDiagram-v2
  [*] --> Address
  Address --> Probe: an address, or one found
  Probe --> Address: no answer, or a TLS not supported
  Probe --> Unencrypted: only HTTP answers, and nobody asked for it
  Unencrypted --> Address: no
  Unencrypted --> Public: yes
  Probe --> Public
  Public --> Address: it waits for its first setup (E08)
  Public --> Password
  Password --> Login
  Login --> Password: refused
  Login --> Address: any other error
  Login --> Reading: status, configuration, limits
  Reading --> Address: the status or the configuration fails: its notice (new)
  Reading --> Notices: repeated keys, notes; then test mode and warnings
  Notices --> Status: the section opens by itself
```

**A live section** (AD-52):

```mermaid
stateDiagram-v2
  [*] --> First: entered
  First --> Fresh: a reading
  First --> Silent: a failure that goes on, or 3 s
  Fresh --> Fresh: a reading
  Fresh --> Silent: a failure that goes on, or 3 s
  Silent --> Fresh: a reading
  Silent --> Silent: a failure, its seconds grow
  First --> Over: a failure that ends (ping, traceroute, the site survey)
  Fresh --> Over: the step says that it is over
  Silent --> Over: a failure that ends
  First --> [*]: left
  Fresh --> [*]: left
  Silent --> [*]: left
  Over --> [*]
  note right of Silent: the last data stays, muted
```

**Where each part is proved:**

| Lane | What it proves | Where it runs |
|---|---|---|
| `gate` of each unit | What crosses the bridge (INV-2) | Locally; `rust/audit.jsonl` |
| Live tests against the Python | `Config`s given back, the classes of the live screens, the checks of a field | `cargo test`, locally and in CI |
| `airos-tui-io`'s tests | Each new method of `AirOS` gives what the Python's gives, against the same simulator | `cargo test`, locally and in CI |
| `airos-tui-flows`' tests | Each flow, with a scripted `Prompt` and a `Clock` of the test | `cargo test`, locally and in CI |
| `airos-tui`'s tests of the channel | Numbered commands, their stops, dropped events, cancelled questions, a panic on each thread, a disconnection with a request under way | `cargo test`, with a scripted session thread and keys of the test |
| `TestBackend` | Each widget and section, at 98×30, 80×22 and 60×18, in both languages and both sets of colors; every drawn symbol in the console font, with the fallback on | `cargo test`, locally and in CI |
| `tests/compare_journals.py`, with journeys | What UJ-1 and each screen send (INV-1) | Locally and in CI |
| `emu6` over HTTP and HTTPS | The Rust program on a real airOS 6.3.26 web | Locally; it skips itself where the firmware is missing |
| `bench.py` on the released binary | Memory, Live CPU, the refresh rates, the time to the connection screen | The uConsole, at the release |

**Build order** (sequencing only; `bmad-build` plans the tasks):

| Step | What | Waits for |
|---|---|---|
| 1 | The ground: the rules of order and `modules.rs` with subfolders (AD-47); the `Clock` in the searches and their progress (AD-56); the eleven `__all__` and their lines in this contract | — |
| 2 | The units, by the steps of [their table](#codebase-grounding), with their live tests (AD-57) | 1 |
| 3 | The client: its files, login, reads, tools, the largest answer, forgetting the recent devices (AD-46, AD-49, AD-61) | 1; its reads parse with the units of step 2 |
| 4 | `airos-tui-flows`: `Session`, `Prompt`, connecting, the live loop, the checks of a field (C16, C17, C18, AD-51, AD-52) | 2, 3 |
| 5a | The interface's ground: terminal, theme, glyphs, widgets, bar, panel, `settings.json` (AD-53, AD-54, AD-55, C20) | 1 only: it can go beside 2 to 4 |
| 5b | The channel, and the interface's side of `Prompt`: it draws each question and gives its answer (AD-50, C19) | 5a, and step 4's first story, which defines `Prompt`, C18's events and the commands, and builds the `Prompt` that sends the questions |
| 6 | Connect, with its searches; then UJ-1's first journey (C21) | 4, 5b |
| 7 | Status and Stations; then Graphs, Alignment and airView; then Tools | 6 |
| 8 | `bench.py`'s steps (C22), `emu6`'s lane and airOS 6 over HTTPS (AD-59, AD-60), and the 0.x | 7 |

## Invariants and decisions

Local decisions go on from E02's AD-45. The maintainer decided on 2026-12-20 every difference with the Python that they bring; [Spine impact](#spine-impact-and-deferred) lists them.

| Decision | Invariant or key result | How it holds |
|---|---|---|
| AD-49, AD-52, AD-58 | Same behavior toward the antenna (INV-1) | The Python's order, rates, ends and lock; journeys compared. Status and a password asked again are the maintainer's differences; the daily firmware check waits for E08 |
| AD-48, AD-57 | Done at the gate (INV-2) | No budget is raised; live tests for the classes and for what takes them |
| AD-58, AD-60 | No traffic to real devices (INV-3) | Namespaces and 127.0.0.0/8 |
| AD-50, AD-55 | No secrets in files (INV-4), same data folder (INV-5) | 0600; no file of the Python changes; one writer of `recent.json` at a time, in the Python's order |
| AD-53 | Nothing else to install (INV-6), what the compiler checks (INV-7) | ratatui is linked; no `unsafe` |
| AD-54 | Two languages (INV-9) | Every text through the catalog; screens tested in both |
| AD-50, AD-52 | Live CPU (OKR-3) | 0.63 % of one core measured, with a look at the keys every 50 ms |
| AD-50 | Memory (OKR-2) | Two threads while a section is open, three in a speed test; 2.3 MB measured |
| AD-61 | — | It bounds a broken web, not the session's memory: an answer of 16 MiB would pass OKR-2's bound. The simulator's largest is some tens of KB |

### AD-46 — The client's files, one for each group of pages
- **Binds:** E03 to E08; completes C9
- **Prevents:** one file that six epics grow, as the simulator's `device.rs` did (F1).
- **Rule:** `airos-tui-io/src/airos/` replaces `airos.rs`. Each file is one `impl AirOS` block.

  | File | Holds | Epic |
  |---|---|---|
  | `mod.rs` | The address, `raw`, `probe`, `request`, `reachable` | E02, E03 |
  | `login.rs` | Both logins, what the device says before them, `connect` | E03 |
  | `read.rs` | Status, configuration, board, channels, limits, test mode, warnings, full version | E03 |
  | `tools.rs` | airView, site survey, Device Discovery, the addresses to ping, ping, traceroute, speed test | E03 |
  | `write.rs` | Writing, test mode, the antenna's new address, kicking | E04 |
  | `wireless.rs`, `network.rs`, `services.rs` | Their pages' requests | E05, E06, E07 |
  | `maintenance.rs`, `setup.rs` | Backups, firmware, restart; first setup | E08 |

- **Rule:** A method sends and reads one request, or the ones that the Python's method sends. A sequence that asks the user, waits or repeats is a flow (AD-11).
- **Rule:** Each new method has a test that runs the Python's on the same simulator and compares what both give.

### AD-47 — The rules of order hold for every product crate
- **Binds:** E03 to E09
- **Prevents:** rules that only the simulator obeys (F2).
- **Rule:** In `airos-tui`, `airos-tui-io` and `airos-tui-flows`: no circle of modules, no function of more than 100 lines, one copy of each helper, and no file of `src/` with more than 600 lines. The longest has 495 today.
- **Rule:** `airos-tui-sim` keeps E01's rules as E01 wrote them: no circle (E01-REQ-64), and no file of more than 900 lines but `http.rs` and `argparse.rs` (E01-REQ-65). Its three functions of more than 100 lines stay.
- **Rule:** `rust/airos-tui/tests/modules.rs` checks the circles of every crate, and the 600 lines and the imports of `ui/` in the three. It learns modules in subfolders: each file is a module named by its path, `mod.rs` is its folder's, and `super::` names the parent. Clippy denies `too_many_lines` in the three roots.
- **Rule:** A file that reaches the limit is divided by what it does, in the story that reaches it.
- **Rule:** The modules of `airos-tui/src/ui/` use neither `airos_tui_io::airos`, `airos_tui_io::http`, nor `DeviceLimits`. The same test checks it.
- **Why:** the maintainer chose 600 lines on 2026-12-20. The longest file has 495, and a file is divided before it grows into E01's `device.rs`.

### AD-48 — Where a helper of Python goes
- **Binds:** E03 to E08; completes AD-4 and E02's AD-34
- **Prevents:** a `core-config` over its budget, and a copy of a helper in each unit.
- **Rule:** The builder takes the first that serves:
  1. Rust's std, when it gives the same for every value that can arrive.
  2. A module of the unit, when only that unit needs it.
  3. `core-config`, when two units need it and it fits in the 785 lines.
  4. The lowest unit that all its users already depend on. `device-services` takes `html.unescape` from `device-client`, on which it did not depend: with no circle, and no room in `core-config` (the maintainer, 2026-12-23).
- **Rule:** `fmt_g` stays in `device-limits`: `device-wireless` is its only new user.
- **Rule:** IF none of the four serves, THEN the builder stops and asks the maintainer to sign a `[[size]]` decision in `rust/obligations-decisions.toml`, which rust-anything creates with the first signed decision. E02's AD-34 has what the maintainer accepted.
- **Rule:** Each helper is compared with CPython in its unit's tests.
- **Why:** 29 lines are left. The eleven modules need little that is new: floor division and modulo of floats, and local time, which jiff gives.

### AD-49 — One request at a time, one login, and a password asked again
- **Binds:** E03 to E08; amends C9 and C10
- **Prevents:** two threads that log in at once, and a user left with no way back in.
- **Rule:** `AirOS` has a lock for the turn, as the Python's `_lock`. `request` and `new_password` take it; E04's `ping` and `status_at` will take it too. `raw` and `login` do not.
- **Rule:** `request` logs in again once when the session was lost, inside its turn, as the Python's `_req`.
- **Rule:** `Error::Auth` says which one it is. Every `AuthError` that a login raises is `Refused`, with the device's `detail`. The one of `_req`, and those of E04's `_v6_post_*`, are `Rejected`. `from_unit` gives `Refused`.
- **Rule:** After connecting, a command that gets `Refused` asks for the password through `Prompt`, with the Python's text "Password of {user} on {target}:". `connect`'s own reads never ask: a `Refused` there follows C16's `reading_fails` (the maintainer, 2026-12-25).
- **Rule:** The new password replaces the client's, behind the client's lock. The client's `new_password` does it and runs `login`, with the requests of connecting's login, in one turn: with none, a speed test's ping and that login reached the antenna at once (the maintainer, 2026-12-24). The command then sends its request once more. IF the session is lost again, THEN the request logs in once more, and a second loss is `Rejected`, as in `_req`.
- **Rule:** IF the user cancels, or the antenna refuses again, THEN the command ends with the error. The interface shows the Python's notice, "Access denied".
- **Rule:** A live section has no reading while that question is open. A cancel ends its readings: it keeps its last data, muted, with "Access denied", and sends nothing until it is entered again. The Python goes on, and sends a refused login each second.
- **Rule:** A helper thread never asks: the speed test's pings end at any error, as the Python's.
- **Rule:** `Rejected` is a notice, "Access denied". In a live section it is a failure that goes on, as the Python shows it.
- **Rule:** From `connect` on, every method takes `&self`. What changes later, the web session and from E04 the address, is behind a lock of the client.
- **Rule:** Every lock recovers from a panic that a thread had while it held it (`PoisonError::into_inner`), as `airos.rs` does.
- **Rule:** `airos-tui-io`'s struct `Session` becomes `WebSession`. `Session` is the PRD's: the connection (C16).
- **Why:** asking for the password again is the UX system's, and the maintainer accepted it on 2026-12-20, with a cancel that stops a live section's readings. The request is the login that the Python sends on connecting.

### AD-50 — The interface never waits for the antenna
- **Binds:** E03 to E08; completes AD-11 and AD-15
- **Prevents:** a screen that freezes for 12 s, requests sent from the interface, and two connections at once.
- **Rule:** The main thread draws and reads the keys. The session's thread owns the `Session` and runs one command at a time (C19).
- **Rule:** The interface waits 50 ms at most for a key, then takes every event that arrived. It draws only when something changed.
- **Rule:** Each command has a number and a `Stop` of its own. Leaving a section sets that `Stop`, and the interface goes on at once.
- **Rule:** A command may start a helper thread: today, only the speed test's pings. The helper shares `AirOS` through the turn, ends with its command's `Stop`, and runs under its `catch_unwind`.
- **Rule:** A request already sent is not cut: it ends, or its time runs out. The next command waits for it, and the section says that it is reading.
- **Rule:** Events carry the number of their command. The interface drops those of a command that it left, but for its `Snapshot` and its end (the maintainer, 2026-12-27).
- **Rule:** The interface holds only what the events give it (C19's `Snapshot`). A computation that may ask the antenna, such as a limit that needs a country's channels, runs as a command.
- **Rule:** The bar shows the signal of the last `Reading` while the section that reads is open, and asks for nothing. With no link, with old data or from the panel it shows none (the maintainer, 2026-12-28).
- **Rule:** Disconnecting sends `Disconnect`. The session's thread ends its command, writes `recent.json` with where the antenna is now, and gives `Ended`. Meanwhile the interface shows a progress, "Disconnecting…".
- **Rule:** A new connection, a search from the connection screen and the user's leaving wait for that `Ended`. So one thread at a time writes `recent.json`, in the Python's order.
- **Rule:** A signal does not wait: AD-56 ends the program at once, and `recent.json` is not written again, as in the Python.
- **Why:** the Python waits for the request too, with its screen frozen. Cutting a request would send the antenna something that the Python never sends: a connection closed half way.

### AD-51 — A flow asks through `Prompt`
- **Binds:** E03 to E08; defines AD-11's trait
- **Prevents:** a flow that knows about windows, and a test that needs a terminal.
- **Rule:** `Prompt` has five calls: choose one, fill a form, decide, tell, show progress (C17). A value box is a form with one field; a password is a kind of field.
- **Rule:** A cancelled question gives `None`. A decision gives one of three values: the button pressed, `Cancelled`, or `TimedOut`.
- **Rule:** A form's check of all its fields gives problems, each with its level, its text and the fields it names. An error stays beside the first field that it names. Warnings make the interface ask "Use this value anyway?" before `fill` gives the values.
- **Rule:** `airos-tui-flows` has the `Prompt` that sends the question as an event and waits for its answer on the session's thread; its tests are its interface (the maintainer, 2026-12-25). The interface draws the question and gives the answer. The bar and the panel go on living meanwhile.
- **Rule:** A decision may take a reading: the flow's function, called every second on the session's thread while the question is open. E03 builds it and tests it with a flow of the tests; E04's test box is its first screen.
- **Rule:** IF the interface is gone, or the command's `Stop` is set, THEN every question is cancelled and every progress is stopped.
- **Rule:** A field's check is a function from its text to its error, with no screen, that the interface calls at each key. `airos-tui-flows::fields` has those of an address, a netmask and a number, which live today in `_ask_ip`, `_ask_mask` and `_ask_int`, with the same words.
- **Rule:** Their live test drives the Python's `_ask_ip`, `_ask_mask` and `_ask_int` with a scripted UI, as `tests/test_actions.py` does, and compares each error and each value.

### AD-52 — One loop for every live reading
- **Binds:** E03, E04
- **Prevents:** a rate that differs from the web's in one section, a tool that asks again where the Python stops, and old data with no age.
- **Rule:** `airos-tui-flows::live` has the loop of every reading that repeats (C18). A section gives its step and its rate. The loop gives readings and failures, each with its time.
- **Rule:** The rates and ends are the Python's, but for Status:

  | Section | The next read starts | A failure |
  |---|---|---|
  | Graphs, and Status (new) | 1 s after the last one started; if late, at once | Goes on |
  | Alignment | 1 s after the last one ended | Goes on |
  | airView | What the step says after each read: 800 ms after it ended, or 400 ms when nothing was new; the status goes first when 1 s passed. One `AirviewSession` serves its four views, which are tabs: a tab sends nothing | Goes on |
  | Site survey | 0.5 s after the last one ended, until its scan ends or 60 s pass | Ends at the third in a row |
  | Ping, traceroute | 200 ms after the last one ended, until the count or the last hop | Ends |
  | Speed test | 500 ms after the last one ended, until its time | Goes on |

- **Rule:** A failure that goes on keeps the last reading in sight, muted, with its age.
- **Rule:** The interface says that nobody answers from 3 s after the last answer, or as soon as a read fails, with the seconds since that answer. IF the last answer was an error, THEN it says that error's text until 3 s pass with no other (the maintainer, 2026-12-28).
- **Rule:** An airView that is turned off, or whose management radio is turned on, while it is open goes on at its rate, as in the Python, with its message in the chart's place (the maintainer, 2026-12-26). One that is off as it is entered says so, and reads nothing more.
- **Rule:** Device Discovery's three scans, with their fixed pauses (`ANTENNA_DISCOVERY_SCANS`), are a flow that sleeps on the `Clock` with its command's `Stop`, not a loop.
- **Rule:** The loop takes a `Clock`, so its tests wait for nothing.
- **Rule:** Status takes the last status read while connecting as its first reading. Its next read starts 1 s after that status was asked, or at once when Status opens later than that.
- **Why:** the maintainer decided on 2026-12-20 that Status reads every second while open, as the bar's signal and the UX system's Status do. The Python reads it once. The same day they accepted airView's tabs, which go on reading while the view changes.

### AD-53 — The terminal, and what a panic leaves
- **Binds:** E03 to E08; completes AD-18
- **Prevents:** a screen that closes at a panic that was caught, and a terminal left in raw mode.
- **Rule:** The program does not call `ratatui::init`, `ratatui::run` or `ratatui::restore`. `ui/terminal.rs` enters raw mode and the alternate screen, and a guard's `Drop` leaves both.
- **Rule:** The only panic hook is `airos-tui-io::panic`'s, which writes `last-error.txt` and nothing on the screen.
- **Rule:** The session's thread runs each command under `catch_unwind`. After a panic the `Session` goes on, with its pending changes. The interface shows the notice of EXPERIENCE.md's state "The program failed".
- **Rule:** A flow changes the `Session` only with a whole value at its end, so a panic in the middle leaves the one before.
- **Rule:** The interface runs each key and each drawing under `catch_unwind`. IF a second panic follows with no drawing between both, THEN the program leaves the screen, says it on standard error and ends with status 1.
- **Rule:** `Error::Bug` is shown as a panic is, and its text goes to `last-error.txt`.
- **Rule:** While the screen is on, nothing writes on standard output or standard error.

### AD-54 — The look lives in one place
- **Binds:** E03 to E08
- **Prevents:** a color, a glyph or a cut text that each section decides on its own.
- **Rule:** `ui/theme.rs` has the tokens of [DESIGN.md](../../../ux-system-rust-port/DESIGN.md#colors), for both sets, in 256 and in 16 colors. No other module names a color.
- **Rule:** `ui/glyphs.rs` has every symbol that a screen draws, and its fallback. ratatui's widgets get their borders and symbols from it, never their own sets. A text passes through it when it is drawn, also one of the antenna or of the catalog.
- **Rule:** The fallback is on when the screen is Linux's text console, as the Python's `linux_console` tells it: `TERM` starts with `linux`, or `TMUX` is set and tmux's `#{client_termname}` starts with `linux`.
- **Rule:** The 16 colors are on with the fallback, and when crossterm's `available_color_count()` gives less than 256. That function reads `COLORTERM`, then `TERM`: a terminal that says only `xterm` gets the 16, and `xterm-256color` or `tmux-256color` the 256.
- **Rule:** Widths are ratatui's, in columns. One function cuts with `…`, and one wraps.
- **Rule:** In a text of the antenna, NUL goes away, as the Python's `_clean` does. A tab becomes a space. Any other control character becomes `?`: U+0001 to U+001F, U+007F and U+0080 to U+009F. In a paragraph a line feed ends the line, and `\r\n` is one line end; in a row both are `?`.
- **Rule:** A widget knows nothing of an antenna. A section is a function from its data to rows, and has a test with `TestBackend` in both languages.
- **Why:** the maintainer chose `?` and the space on 2026-12-20: ratatui would drop those characters with no trace. dialog gets them as they are.

### AD-55 — The colors in `settings.json`
- **Binds:** E03
- **Prevents:** a file for each thing to remember.
- **Rule:** The Data folder gets `settings.json`, an object, written as `recent.json` is: indent 1, mode 0600, through a new file that takes its place.
- **Rule:** `colors` is `dark` or `light`. Any other value, or a file that cannot be read, is `dark`, with no message.
- **Rule:** The program keeps the names that it does not know.
- **Rule:** It writes the file when the user changes the colors. IF it cannot, THEN the colors change for this run, with no message.
- **Why:** the maintainer chose the name and the format on 2026-12-20, so that a later preference needs no new file.

### AD-56 — Searches inside the interface
- **Binds:** E03; amends C11
- **Prevents:** a second Ctrl+C handler, a search with no progress, and tests that wait for real seconds (F7, F8).
- **Rule:** `discover` and `listen_neighbors` take a `Clock`, as the active search does.
- **Rule:** `active::scan` takes a function that it calls with the addresses asked, of how many, and whether it is the second round, as the Python's `progress`.
- **Rule:** Each search of the interface has its own `Stop`, which Esc sets. `stop_at_ctrl_c` serves only `--discover`.
- **Rule:** In the interface Ctrl+C is a key, not a signal. SIGHUP and SIGTERM end the program with 128 plus their number, only where they are at their default, as `_end_on_signal` does. A SIGINT from outside ends it with 0, as the Python's `KeyboardInterrupt`. Each ends the program at once: it leaves the screen, closes `--debug`'s `debug.log`, and waits for no session.
- **Rule:** Each search of the interface runs on a thread of its own, before connecting and from Tools. The session stays connected meanwhile, and sends nothing (the maintainer, 2027-01-01).
- **Rule:** That thread resolves the names too. `discover` takes its resolver from who calls it, as `target_problem` does, and looks at its `Stop` after each name, before it sends.
- **Rule:** With no IPv4 address on this computer, a search says the Python's `NO_IPV4` text and blames neither the antenna nor the network (E02-REQ-83.2).

### AD-57 — The classes of the live screens
- **Binds:** E03
- **Prevents:** the data of the graphs and of airView, which gate never sees, proved by nothing.
- **Rule:** `ChartData`, `LinkGraphs`, `AirviewData` and `AirviewSession` are ported in their units, with no I/O, with the functions that take them ([the units' table](#codebase-grounding)).
- **Rule:** `AirviewSession` does not ask the antenna. It says whether it wants the status, takes both answers and gives its interval; the flow asks (AD-41's rule).
- **Rule:** Each has a live test: the same random sequence of answers to the Rust and to the Python, with the state and the drawn text compared after every step. The sequences have failures, repeated data and missing fields.
- **Rule:** The story of each unit lists in its plan every name that `bridge` drops (AD-37).

### AD-58 — Journeys compare what both interfaces send
- **Binds:** E03 to E09; completes AD-12 and E02's AD-43
- **Prevents:** two interfaces with different keys that nobody can compare.
- **Rule:** A case of `tests/compare_journals.py` may be a journey: steps, each with the keys of each program and the text that says it is there on each (C21). It runs in a tmux of its own, inside the case's namespace.
- **Rule:** The script cuts each journal at the steps, and compares step by step. A step may change the simulator before its keys, as when the antenna forgets a session, and say how long it stays open.
- **Rule:** In a step that is not live, both sequences are equal.
- **Rule:** In a live step, both send the same distinct requests, each first in the same order. The mean time between two equal requests differs by 20 % at most.
- **Rule:** The speed test's pings are a sequence of their own, as C12's datagrams are.
- **Rule:** A step that differs on purpose names each difference, with its reason (C21's `differs`): a request that only one program sends, or one that a program sends more times. The script takes those out and compares the rest. It fails when a named difference is not there, and on any other.
- **Rule:** Each journey ends by leaving both programs, so a request at the end is compared too.

### AD-59 — An airOS 6 over HTTPS is an antenna like any other
- **Binds:** E03 to E08; settles OQ-6's first half and OQ-8
- **Prevents:** a program that refuses an antenna which it can open.
- **Rule:** The program connects to an airOS 6 over HTTPS when rustls can, with no notice. The maintainer decided it on 2026-12-20; the PRD's scope changes with it.
- **Rule:** IF rustls cannot, THEN it says AD-39's text, as with any other antenna.
- **Rule:** The documents promise only what was tried: airOS 6.3.26.
- **Rule:** The journeys run on airOS 6 over HTTP and through `tests/tls_front.py`.
- **Why:** the Python sends the same requests over both. Refusing it would take code; opening it takes none.

### AD-60 — What measures and what stands in for an antenna
- **Binds:** E03 to E09; completes E01's AD-29
- **Prevents:** a grade that changes with the simulator, and a real web that only the Python ever met.
- **Rule:** The story of `bench.py`'s steps measures the Python version with both simulators first.
- **Rule:** IF no figure differs by more than 10 %, THEN `bench.py` grades both programs with the Rust simulator. IF one does, THEN the Python simulator stays the default, and the maintainer decides at the next 0.x.
- **Rule:** `bench.py` has one table of steps for each program (C22). A screen that it waits for keeps its marker.
- **Rule:** `emu6.py`'s `start` takes the web's protocol. With HTTP, its `lighttpd.conf` has no `$SERVER["socket"]` block.
- **Rule:** `tests/test_emu6.py` also runs the Rust program, over both: it connects, reads Status and leaves.

### AD-61 — The largest answer of an antenna
- **Binds:** E03 to E08; amends C8 and completes C9
- **Prevents:** a broken or hostile web that fills the memory with one answer (F23, its first half).
- **Rule:** `AirOS` reads 16 MiB of a body at most. The support file, which is larger, gets its own limit from E08.
- **Rule:** IF a body goes past its limit, THEN `AirOS` stops reading and gives a bad answer (C8's `BadAnswer`). The user reads that the device answered badly.
- **Rule:** The active search keeps C8's limit, which cuts and goes on, as the Python's `read(65536)`.
- **Why:** the maintainer decided it on 2026-12-20. The largest answer of the simulator is the configuration, some tens of KB.

## Stack

One new dependency of the released program, built and run here on 2026-12-20:

| Name | Version | Use |
|---|---|---|
| ratatui | 0.30.2, with `crossterm` and no default features | The interface (AD-15) |

crossterm 0.29.0 comes with it and is used as `ratatui::crossterm`, so there is never a second version. `airos-tui-flows` takes no new dependency.

## Spine impact and deferred

**Spine amendments.** The architect applies them with this design's commit, as the maintainer agreed to each decision:

| What changes | Why |
|---|---|
| Contract index: `Session`, `Prompt` and `bench.py`'s steps settled; C18 to C21 new | [contract.yaml](contract.yaml) |
| Context, "Settled by the PRD": airOS 6 over plain HTTP only. AD-13's Why: airOS 6 over HTTPS is out | AD-59 |
| Convention "Product crates": `airos-tui-flows`, the 600 lines, modules in subfolders, `ui/` with no client; the simulator keeps its own | AD-47 |
| Convention "Data folder": `settings.json` | AD-55 |
| AD-4: the order in which a helper finds its place | AD-48 |
| AD-18: no `ratatui::init` | AD-53 |
| Checks before shipping: `emu6` against the Rust version from E03, not E09 | AD-60 |
| Deferred table: OQ-6's first half, OQ-7, the `Prompt` and the fallback table | AD-51, AD-54, AD-59, AD-60 |
| OQ-8 answered: TLS 1.2 with ECDHE and AES-GCM | [Measured](#context-and-inherited-spine) |

**Differences with the Python.** Each story that brings one writes it in `docs/design.md`, "Where the Rust program differs from the Python one". The maintainer decided all of them on 2026-12-20:

| Difference | Decision |
|---|---|
| Status reads the status every second while open | AD-52 |
| The colors are remembered in `settings.json` | AD-55 |
| An airOS 6 over HTTPS opens where rustls can | AD-59 |
| An answer is read up to 16 MiB | AD-61 |
| After connecting, a refused login asks for the password again; in a live section, a cancel stops its readings | AD-49 |
| airView's views are tabs: changing the view sends nothing, and the reading goes on. The Python's menu between two views reads nothing | AD-52 |
| A control character of the antenna is drawn as `?`, a tab as a space | AD-54 |
| A failed read of the status or of the configuration after the login goes back to the list, with its notice; the Python ends | C16 |

Story 8 brings eight more, which its ticket lists; the maintainer accepted them on 2026-12-25. Story 9 brings one more, a speed test that can be stopped while it starts; accepted on 2026-12-26. Story 10 brings four, which its ticket lists; accepted on 2026-12-27. Story 11 brings nine, some of them the `ux-epic`'s, which its ticket lists; accepted on 2026-12-28. Story 13 brings seven, the `ux-epic`'s, which its ticket lists; accepted on 2026-12-29. Story 14 brings eight, most of them the `ux-epic`'s, which its ticket lists; accepted on 2026-12-31. Story 15 brings seven, the `ux-epic`'s, which its ticket lists.

Until E08, the 0.x does not send the daily firmware check that the Python sends on connecting. C21 names it, and E08 removes that line. It is not a difference of 3.0.0, so it does not go to `docs/design.md`. Nor do the first setup, until E08, and the notices just after connecting with "Got it" alone, until E04 and E08 (the maintainer, 2026-12-25).

**For the PRD's owner** (John): its scope, its non-goals, the "Nothing left out" counter-metric, INV-1 and OQ-5 say that airOS 6 over HTTPS is out, because its web only speaks TLS 1.0. For 6.3.26 that is false, and the maintainer took it in (AD-59). INV-1 then reads "on airOS 8 and on airOS 6". The product owner makes the initiative and the epics that copy INV-1 follow.

**For the UX designer** (Sally): the UX system's open question on OQ-6 is answered: an airOS 6 over HTTPS has no state of its own (AD-59). EXPERIENCE.md's "Session ended" holds as it is (AD-49).

**For the product owner** (Sofia), when she slices this epic:

- Each notice of connecting has here one button, "Got it". [C16](contract.yaml) lists the buttons that come later, with their epics.
- The daily firmware check is E08's. Until then the Python sends `POST /api/fw/update-check` on connecting and the Rust does not: C21 names it.
- An antenna that waits for its first setup: E03 says so, and that this version does not do it. E08 brings it.
- The epic's Notes: its open questions and E02's hand-offs are settled here, as the tables below say.

**The epic's open questions, settled here:**

| Question in the epic's Notes | Settled by |
|---|---|
| The `Prompt` trait and the widget set | AD-51, AD-54, C17 |
| The Session; `bench.py`'s steps | C16, C22 |
| OQ-6, its first half | AD-59 |
| Which simulator grades | AD-60 |
| OQ-7 | Yes: measured; AD-60 |
| The colors file | AD-55 |

**What E02 left to this epic:**

| Hand-off | Settled by |
|---|---|
| Where the client's code goes; the rules of order; where a helper goes (action 1: F1, F2, F9) | AD-46, AD-47, AD-48 |
| The lock of the login, and `Auth`'s `detail` | AD-49 |
| The eleven `__all__` | Build step 1; [contract.yaml](contract.yaml), `unit_seam` |
| "Forget these devices", which removes `recent.json` | C20: `airos-tui-io::recent` forgets them; the connection screen asks first, as the Python |
| Whether this computer reaches a web, before leaving an antenna | C9's `reachable` |
| The active search's progress | AD-56 |
| No IPv4 address on this computer (E02-REQ-83.2) | AD-56 |
| The `Clock` in the other searches (F7); Ctrl+C with more than one search (F8) | AD-56 |
| F23: an answer of any size; a request that cannot be cancelled | AD-61; AD-50, which cancels none, as the Python |

**Deferred to `bmad-build`:** the fields of each struct beyond the contract; the domains' values; the files inside `ui/` beyond those named; the texts of the new notices, with their Spanish.

**Deferred to others:**

| Decision | Owner | Revisit when |
|---|---|---|
| From how many dB below the best the alignment's figure turns yellow | E03's `ux-epic` | Before the alignment's story |
| OQ-6, its second half: a change that leaves an airOS 6 only on HTTPS | E04's `arch-epic` | Its first flow |
| Pending changes and Test mode in the `Session` | E04's `arch-epic` | Its first flow |
| What a write does when its time ran out (F23, last part) | E04's `arch-epic` | Its first flow |
| Which simulator grades, if the Python version's figures differ by more than 10 % | The maintainer | The next 0.x after `bench.py`'s first run |

## Open questions

- **Do older airOS 6 releases speak TLS 1.2?** Only 6.3.26 was tried. Who: the maintainer, from any older image available locally, with no real device. Nothing waits for it: AD-59 promises only 6.3.26, and AD-39 tells the user of an older TLS.
