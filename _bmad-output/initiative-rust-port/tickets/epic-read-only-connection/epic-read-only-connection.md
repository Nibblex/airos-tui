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
refined: false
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
| OKR-2 — Memory | Peak resident memory (VmHWM) of the program's process in the session | 34 MB (31 MB once connected) | ≤ 15 MB | ≤ 8 MB | ≤ 4 MB | `bench.py` on the uConsole, at each release from E03 on | — |
| OKR-3 — Live CPU | Mean CPU of the program's process over each 60 s airView window (waveform, then waterfall), as a share of the Python version's; each window must meet the band | Waveform 14.7 %, waterfall 14.8 % of one core | ≤ 50 % of the Python's (about 7.4 % of one core) | ≤ 20 % of the Python's (about 2.9 %) | ≤ 10 % of the Python's (about 1.5 %) | `bench.py` on the uConsole, at each release from E03 on; the graphs (0.6 % today) are reported, not graded | — |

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

## Done when

- UJ-1 runs against the simulator as a tmux scenario, and the maintainer then walks it in the field, with the authorization INV-3 asks.
- The journals of UJ-1 run by the Python and by the Rust airos-tui against the Rust simulator match (AD-12, INV-1).
- Every screen of 2.1.1 in this epic's scope runs against the simulator with matching journals: recent devices, the antenna's Device Discovery, status, stations, graphs, alignment, airView, site survey and the network tools.
- A panic during a user action restores the terminal and says what happened (AD-18).
- Its eleven units pass `rust-anything gate` (INV-2).
- `bench.py` drives the new live screens and reports, on the 0.x's aarch64 binary, Memory (OKR-2, Passable 15 MB or less), Live CPU (OKR-3, Passable 50 % of the Python's or less) for each airView window, the refresh rates and the time to the connection screen, recorded with the 0.x; a result below Passable does not hold this epic (OQ-1 decides at 3.0.0).
- Every screen shows its texts in the chosen language and draws only glyphs of the Linux console font or of its fallback table (INV-9, AD-15).
- Its 0.x pre-release is on GitHub.

## Boundaries

- Non-goal: any write to the antenna (E04 onward).
- Non-goal: deciding how the screens look and behave; the UX system settles it (OQ-3).
- Non-goal: kicking stations and reconnecting (E04), and choosing an access point of the site survey (E05); here both are lists to read.
- Touch point: `tests/bench/bench.py` — gets the steps through the new live screens; owner: this epic.
- Touch point: `tests/emu/emu6.py` — runs the Rust version over HTTP and over HTTPS, with no real device (OQ-7 settled: yes; E03's AD-60).
- Touch point: `airos-tui-io` (the `AirOS` client, the error enum, `Clock`, the Data folder), the journal comparison script and the units gated in E02 — consumed; owner: epic-binary-and-discovery.
- Touch point: the Session, the `Prompt` trait, the widgets and this epic's gated units — consumed by E04 to E08.

## References

- parent — _bmad-output/initiative-rust-port/initiative-rust-port.md, sections OKRs, Capabilities, Invariants
- prd — _bmad-output/initiative-rust-port/prd-rust-port/prd-rust-port.md, sections Epic map E03, Journeys (UJ-1), Deferred decisions and risks (OQ-3, OQ-6, OQ-7)
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections Capability map, Contract index, Explicitly deferred decisions (AD-11, AD-12, AD-15)
- architecture — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md and its contract.yaml: AD-46 to AD-61, C16 to C22, the build order
- ux — _bmad-output/initiative-rust-port/ux-system-rust-port/ux-system-rust-port.md, with its EXPERIENCE.md (behavior) and DESIGN.md (look)
- ux — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/ux-epic-read-only-connection.md and its EXPERIENCE.md: each screen of this epic, its states, its new texts, and pictures E1 to E12
- benchmark — tests/bench/bench.py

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
