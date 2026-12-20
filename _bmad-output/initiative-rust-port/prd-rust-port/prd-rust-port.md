---
title: "airos-tui in Rust"
template: prd
version: 1.6.0
status: final
created: "2026-12-12"
updated: "2026-12-20"
sources: [_bmad-output/initiative-rust-port/brief-rust-port/brief-rust-port.md, _bmad-output/initiative-rust-port/research/rust-anything-analyze.md, README.md, docs/design.md, AGENTS.md]
---

# airos-tui in Rust

## Table of Contents

- [Problem and users](#problem-and-users): why a Rust rewrite, the maintainer and other users
- [OKRs](#okrs): O1, OKR-1 to OKR-4 (start, memory, live CPU, size), counter-metrics
- [Scope and non-goals](#scope-and-non-goals): v1 (3.0.0), later, never, the TLS it opens, what changes for users
- [Invariants](#invariants): INV-1 to INV-9
- [Shared nouns and seams](#shared-nouns-and-seams): antenna, pending changes, test mode, data folder, unit; outside systems
- [Journeys](#journeys): UJ-1 to UJ-5
- [Capabilities Matrix](#capabilities-matrix): CAP-1 to CAP-12, their epics and key results
- [Epic map](#epic-map): E01 to E09, in order
- [Deferred decisions and risks](#deferred-decisions-and-risks): OQ-1 to OQ-7, risks, milestones

## Problem and users

**Readers:** the maintainer, the architect, the product owner and the coding agents who slice and build the epics. This document builds on the [brief](../brief-rust-port/brief-rust-port.md), the [rust-anything analysis](../research/rust-anything-analyze.md), [docs/design.md](../../../docs/design.md), [README.md](../../../README.md) and [AGENTS.md](../../../AGENTS.md).

**Problem.** airos-tui 2.1.1 configures airOS 8 and airOS 6 antennas from a terminal, exactly as each antenna's web does. It is a Python program: the host needs Python 3.10+ and `dialog` or `whiptail`, it starts in about 0.6 s and peaks at about 34 MB on the uConsole (see [OKRs](#okrs)), and a type error shows only when that code path runs.

**What this is.** A rewrite in Rust: the program is one executable with its own terminal interface. The behavior toward each antenna stays the same, proved unit by unit with rust-anything against the Python version. The screens are redesigned freely. The simulator is ported too, as a second binary. The wait for the antenna does not get shorter; the gain is in startup, memory, the live screens and the compiler's checks.

**Who it serves.**

- **The maintainer**, daily, on a uConsole (Raspberry Pi CM4, aarch64, terminal only), configuring antennas in the field over SSH or the console.
- **Anyone who wants to install it**: people who configure Ubiquiti airMAX antennas from a terminal and today install it from PyPI or GitHub.

## OKRs

**O1 — Lighter and faster than the Python version.** The maintainer grades it on the uConsole.

"Today" is the Python version on the uConsole, measured on 2026-12-12 with Python 3.15.3 on the `rust-port` branch at `ded6212` (the code of 2.1.1). It ran against the simulator on 127.0.0.x. [tests/bench/bench.py](../../../tests/bench/bench.py) takes every measure, for the Python version or for a binary. Its session for OKR-2 and OKR-3: connect to the airOS 8 simulator, then 60 s of graphs, 60 s of airView's waveform and 60 s of its waterfall.

| ID | Measure | Today | Passable | Good | Excellent | How and when | Epics |
|---|---|---|---|---|---|---|---|
| **OKR-1 — Start** | `airos-tui --version`, median of 20 runs | 593 ms (490 ms on 2026-11-16) | < 50 ms | < 20 ms | < 10 ms | `bench.py` on the uConsole, at each 0.x release and at 3.0.0 | E02 |
| **OKR-2 — Memory** | Peak resident memory (VmHWM) of the program's process in the session | 34 MB (31 MB once connected) | ≤ 15 MB | ≤ 8 MB | ≤ 4 MB | `bench.py` on the uConsole, at each release from E03 on | E03 |
| **OKR-3 — Live CPU** | Mean CPU of the program's process over each 60 s airView window (waveform, then waterfall), as a share of the Python version's; each window must meet the band | Waveform 14.7 %, waterfall 14.8 % of one core | ≤ 50 % of the Python's (about 7.4 % of one core) | ≤ 20 % of the Python's (about 2.9 %) | ≤ 10 % of the Python's (about 1.5 %) | `bench.py` on the uConsole, at each release from E03 on. The graphs (0.6 % today) are reported, not graded | E03 |
| **OKR-4 — Size** | The stripped aarch64 `airos-tui` binary (the simulator's binary not counted), against Python 3.10+, `dialog` and the 2.9 MB package | Python 3.10+, `dialog` and the package | ≤ 15 MB | ≤ 8 MB | ≤ 4 MB | `bench.py`, at each release | E02 |

Below Passable at 3.0.0, the maintainer decides then whether to hold the release (OQ-1).

**Counter-metrics:**

- **Same refresh rate**, for Live CPU (OKR-3): the live screens read as each web reads (status every 1 s with its last 120 points; airView every 800 ms, or 400 ms when nothing was new, with its last 24 reads).
- **Nothing left out**, for Memory (OKR-2) and Size (OKR-4): 3.0.0 does everything 2.1.1 does, except HTTPS toward a web with no TLS that rustls speaks.
- **Time to the connection screen**, for Start (OKR-1): `bench.py` measures it alongside, as the median of 20 runs. It shall not be slower than the Python version's: 600 ms today.

## Scope and non-goals

**In v1 (3.0.0):**

- Everything airos-tui 2.1.1 does toward airOS 8 antennas, with the same behavior.
- Everything airos-tui 2.1.1 does toward airOS 6 antennas, over plain HTTP and over HTTPS. airOS 6.3.26's web speaks TLS 1.2, which rustls opens (measured in `emu6` on 2026-12-20).
- The discovery of airOS 8 and airOS 6 antennas: Ubiquiti discovery, CDP, LLDP and the active scan.
- Its own terminal interface, redesigned freely, in English and Spanish.
- The simulator, for airOS 8 and airOS 6: a second binary, `airos-tui-simulator`, in each release and in `cargo install`, as pip installs two commands today.
- Linux on aarch64 and x86_64.
- Binaries in each GitHub release and, from 3.0.0, `cargo install airos-tui`. Pre-releases 0.x on GitHub alone as the epics land (from source, `cargo install --git`), so the maintainer uses the Rust version in the field part by part.

**Later:**

- Windows and macOS: after v1.
- New features toward the antennas: once v1 matches the Python version.

**Never:** nothing is ruled out. Managing fleets of antennas, devices other than airMAX, SSH to the antenna, a web or graphical interface and configuring several antennas at once by script all stay open, as new features after v1.

**Narrows the brief:** the Rust version opens HTTPS only where the antenna's web speaks a TLS that rustls has: TLS 1.3, or TLS 1.2 with ECDHE and AES-GCM or ChaCha20. airOS 8.7.25 and airOS 6.3.26 do. Toward a web with only TLS 1.0 or older ciphers, the program says that it does not support its TLS and offers its HTTP address (the spine's AD-13). The last Python release on PyPI (2.x) stays the tool for such a web. Older releases were not tried: the spine's OQ-9 for airOS 8, E03's open question for airOS 6. Until 1.6.0 this line left all of airOS 6 over HTTPS out, on the belief that its web only spoke TLS 1.0; the maintainer took it in on 2026-12-20 ([E03's AD-59](../tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md#ad-59--an-airos-6-over-https-is-an-antenna-like-any-other)).

**What changes for users of airos-tui 2.1.1:**

| Stays | Changes | Removed |
|---|---|---|
| What is sent to and read from each antenna (airOS 8; airOS 6) | The interface: its own, no `dialog` or `whiptail` | HTTPS toward a web with only TLS 1.0 or older ciphers: the program offers its HTTP address |
| The data folder `~/.local/share/airos-tui/` and its files, read and written | The command line and the `--json` output: no contract with scripts | The Python interpreter on the host |
| English and Spanish | The version: 3.0.0 | |
| | The install: a binary or crates.io; PyPI stays at the last Python version | |

**During the port:** `main` takes bug fixes only, and each fix on `main` is recorded again for the Rust unit it touches.

## Invariants

Every epic inherits these rules. Three come from the brief's [success criteria](../brief-rust-port/brief-rust-port.md#success-criteria) and keep its ids beside their own; the rest come from [AGENTS.md](../../../AGENTS.md), the [README](../../../README.md#what-goes-where) and the maintainer's decisions.

- **INV-1 — Same behavior toward the antenna** (brief SC-1): The Rust version shall send each antenna the requests, keys and values the Python version sends, on airOS 8 and on airOS 6.
- **INV-2 — Done at the gate:** IF `rust-anything gate` has not passed on a unit, THEN the builder shall not mark that unit done.
- **INV-3 — No traffic to real devices:** IF the maintainer has not authorized it for the current task, THEN the agent shall not send traffic to a real device or network.
- **INV-4 — No secrets in files:**
  - Contributors and agents shall keep passwords, keys and other secrets out of the code, fixtures, documents and logs.
  - The Rust version shall create its backups, `debug.log` and `recent.json` readable only by their user.
- **INV-5 — Same data folder:** The Rust version shall read and write the files of `~/.local/share/airos-tui/` (or `$XDG_DATA_HOME/airos-tui/`) in the Python version's formats.
- **INV-6 — Nothing else to install** (brief SC-2): The `airos-tui` executable shall run with no Python interpreter, `dialog` or `whiptail` on the host.
- **INV-7 — What the compiler checks** (brief SC-5):
  - The released Rust code shall contain no `unsafe`.
  - The released Rust code shall pass `cargo clippy -- -D warnings`.
- **INV-8 — Nothing leaves the user's networks unasked:** IF the user has not asked for a firmware check, download or release notes, THEN the Rust version shall send nothing beyond the user's networks.
- **INV-9 — Two languages:** The Rust version shall show every user-facing text in the language the user chose, English or Spanish.

INV-7 covers the project's own code in the releases: not its dependencies, and not the temporary PyO3 bridge, which 3.0.0 does not ship.

## Shared nouns and seams

| Noun | What it is | Major states | Record held by | Epics |
|---|---|---|---|---|
| **Antenna** | An airOS 8 or airOS 6 antenna: its address, web protocol and port, MAC, board and firmware | found, connected, in test mode, restarting | The antenna | E02–E08 |
| **Discovered device** | An antenna found by Ubiquiti discovery, CDP, LLDP or the active scan | found, chosen | The program, in memory | E02, E03, E06 |
| **Session** | The login to an antenna's web: its cookie and token | none, logged in, expired | The program, in memory | E03–E08 |
| **Device configuration** | The antenna's `system.cfg` as read: its keys and values | read, out of date (changed on the antenna) | The antenna | E03–E08 |
| **Pending changes** | The keys prepared and not yet applied | empty, prepared, in test, kept, reverted | The program, in memory | E04–E08 |
| **Test mode** | The antenna running the applied changes without saving them, until confirmed or timed out | off, running, kept, reverted | The antenna | E04–E08 |
| **Limits** | What the web checks a value against: the board's power range, the country's table, channels and widths | read | The antenna (`board.info`, the country tables) | E04, E05 |
| **Backup** | A configuration file: the antenna's own (airOS 8) or airos-tui's | saved, uploaded, loaded as pending changes | The data folder | E04, E08 |
| **Data folder** | `~/.local/share/airos-tui/`: backups, firmware, recent devices, debug log, last error | — | The user's computer | E02–E08 |
| **Message catalog** | Every user-facing text, in English and Spanish | — | The repository: `airos_tui/locales/es.json`, and the Rust's copy in `airos-tui-catalog` | All |
| **Simulator** | The fake airOS 8 and airOS 6 antenna the tests run against, shipped as `airos-tui-simulator` | — | The repository | All |
| **Unit** | A piece of the Python version ported with rust-anything: its recording, its Rust port and its gate | recorded, ported, gated | The repository (`rust/`) | All |

```mermaid
stateDiagram-v2
  [*] --> Empty
  Empty --> Prepared: a change in a section, or a backup loaded
  Prepared --> Prepared: configuration changed on the antenna, re-read, changes prepared again
  Prepared --> Empty: applied at once, where the web saves at once
  Prepared --> InTest: apply with test mode
  InTest --> Kept: confirm
  InTest --> Reverted: revert or time runs out
  Kept --> Empty
  Reverted --> Prepared: changes stay pending
```

**Seams:**

| System | What crosses | Owner of the other side |
|---|---|---|
| The antenna's web: airOS 8 API and CGIs; airOS 6 CGIs | HTTP requests and answers, configuration files, firmware files | Ubiquiti's firmware |
| Ubiquiti's update server and downloads | The firmware check (model, version, MAC's md5, language); the firmware, its license and release notes | Ubiquiti |
| The local networks | Ubiquiti discovery (UDP 10001), CDP and LLDP (raw sockets, root), the ARP table, the interfaces' addresses | The Linux host |
| The terminal | Keys in, screens out; over SSH or the Linux console and its fonts | The host |
| The Python version | Recordings of its behavior; the PyO3 bridge while a unit is in progress | The maintainer (`main` branch) |
| QEMU emulation (`emu6`, `emu8`) | The real airOS 6.3.26 web and airOS 8.7.25 API, run locally | The maintainer (`tests/emu/`) |
| GitHub releases, crates.io and PyPI | The binaries, the crate, and the last Python release's notice | The maintainer |

```mermaid
flowchart LR
  T[Terminal] <--> R[airos-tui in Rust]
  R <-->|HTTP / HTTPS| A[Antenna's web]
  R <-->|discovery, CDP, LLDP, ARP| N[Local networks]
  R -->|only when asked| U[Ubiquiti update server]
  R <--> D[(Data folder)]
  P[Python version] -->|recordings| G[rust-anything gate]
  G --> R
  S[Simulator / QEMU emulation] <-->|tests| R
  R --> REL[GitHub releases / crates.io]
  P -->|last release, with its notice| PYPI[PyPI]
```

## Journeys

| ID | Who | Starts from | Gets | Steps (epic) |
|---|---|---|---|---|
| **UJ-1 — Check and align at the tower** | The maintainer, on the uConsole | An antenna whose IP is unknown | The link seen and the antenna aimed, nothing changed | discover (E02) → connect (E03) → status and stations (E03) → alignment and airView (E03) |
| **UJ-2 — Change without losing the antenna** | The maintainer | Connected to an antenna in service | A change of frequency, power or IP applied without being locked out | prepare the change (E05, E06) → apply with test mode (E04) → follow the antenna if it moves (E04) → confirm (E04) |
| **UJ-3 — A freshly reset antenna** | The maintainer | A factory-default antenna, sometimes without internet | The antenna ready to install | first setup (E08) → sections (E05–E07) or a backup (E08) → firmware downloaded on the uConsole (E08) |
| **UJ-4 — From Python to Rust** | A user of airos-tui 2.x | `pipx upgrade airos-tui` | The Rust version installed, with their recent devices and backups intact | notice in the last PyPI release (E09) → binary (E02) or `cargo install` (E09) → same data folder (E02) |
| **UJ-5 — Try it without an antenna** | Someone new | `airos-tui` and `airos-tui-simulator` just installed | A look at how it works before using it on an antenna | start the simulator (E01) → connect and walk through it (E03, E04) |

UJ-2 branches on how the test ends:

```mermaid
flowchart LR
  A[Prepare the change] --> B[Apply with test mode]
  B --> C{Address, port or protocol moved?}
  C -- yes --> D[Find the same antenna by its MAC]
  C -- no --> E{The maintainer decides}
  D --> E
  E -- keep --> F[Saved on the antenna]
  E -- revert --> G[Previous device configuration]
  E -- time runs out --> G
  F --> H[Point at where the antenna answers]
  G --> H
```

## Capabilities Matrix

| ID | Capability | Owning Epics | OKRs Moved |
|---|---|---|---|
| **CAP-1** | **Simulated antenna:** a fake airOS 8 and airOS 6 antenna for the tests and for trying the program | E01 | — (the bench of OKR-2 and OKR-3) |
| **CAP-2** | **The binary and its release:** command line, languages, data folder, binaries and crate | E02, E09 | OKR-1, OKR-4 |
| **CAP-3** | **Discovery:** Ubiquiti discovery, CDP, LLDP, the active scan, and the web's Device Discovery run by the antenna | E02, E03 | — |
| **CAP-4** | **Connection:** the connection screen, recent devices, login and the session | E03 | OKR-2 |
| **CAP-5** | **Live monitoring:** status, stations, graphs, alignment, airView, site survey and the network tools | E03 | OKR-2, OKR-3 |
| **CAP-6** | **Safe apply:** pending changes, [safe writes](../../../docs/design.md#test-mode-and-safe-writes) (the configuration read again before writing), test mode, following the antenna, the local backup, and searching and editing any configuration key | E04 | — |
| **CAP-7** | **Wireless settings:** the quick settings (name, SSID, WPA2 key, power) and the Wireless section | E04, E05 | — |
| **CAP-8** | **Network settings:** network modes, management VLAN, LAN and DHCP, PPPoE, port forwarding, firewall, VLANs and bridges | E06 | — |
| **CAP-9** | **Services and system settings:** the Services page, UISP, the device, the date, the accounts and the location | E07 | — |
| **CAP-10** | **Maintenance:** firmware update, the antenna's backups, reboot, reset and the support file | E08 | — |
| **CAP-11** | **First setup:** an airOS 8.7.x just reset and airOS 6.3's first login | E08 | — |
| **CAP-12** | **Leaving the Python version:** the last PyPI release's notice and the Python version retired | E09 | — (E09 grades all of O1) |

CAP-6 to CAP-11 move no key result of O1. INV-1 and the counter-metric "Nothing left out" check them.

## Epic map

The epics go in order, E01 to E09. Each one from E02 on ends in a 0.x pre-release that the maintainer uses in the field. E01 comes first: it needs no other epic, and every later epic tests against the simulator.

### E01: Simulator in Rust
- **Owns:** CAP-1. **Moves:** no key result; it is the bench for Memory (OKR-2) and Live CPU (OKR-3).
- **Delivers:** `airos-tui-simulator` in Rust, for airOS 8 and airOS 6, to the tests and to anyone trying the program (UJ-5).
- **Done when:** its units pass `rust-anything gate` against the Python simulator, and the Python suites pass against it.
- **Needs:** how the units are cut (OQ-4).

### E02: Binary and discovery
- **Owns:** CAP-2, CAP-3. **Moves:** Start (OKR-1), Size (OKR-4).
- **Delivers:** the `airos-tui` binary with `--version`, both languages, the data folder and `--discover`, for the maintainer in the field (UJ-1's first step).
- **Done when:** the first 0.x release is on GitHub, and `airos-tui --discover --target 127.0.0.1` lists the simulator's antenna.
- **Needs:** the simulator from E01 for its tests; the HTTPS stack (OQ-5).

### E03: Read-only connection
- **Owns:** CAP-4, CAP-5 and the antenna's own discovery (CAP-3). **Moves:** Memory (OKR-2), Live CPU (OKR-3).
- **Delivers:** the base of the new interface, the connection screen and every screen that only reads, for the maintainer at the tower.
- **Done when:** UJ-1 runs against the simulator, and the maintainer then walks it in the field.
- **Needs:** E02; the interface library (OQ-2) and the screens' design (OQ-3).

Saved for this epic:
- `tests/bench/bench.py` gets the steps through the new interface's live screens.

### E04: Writing with test mode
- **Owns:** CAP-6 and the quick settings (CAP-7). **Moves:** no key result.
- **Delivers:** pending changes, safe writes, test mode, following the antenna when it moves, the local backup, and searching and editing any configuration key.
- **Done when:** UJ-2 runs against the simulator with a quick setting, through keep, revert and a timed-out test.
- **Needs:** E03; an airOS 6 left only on HTTPS (OQ-6).

### E05: Wireless
- **Owns:** CAP-7. **Moves:** no key result.
- **Delivers:** the Wireless section: mode, SSID, country, frequency, power, security, MAC ACL and the radio on or off.
- **Done when:** UJ-2 runs against the simulator with a change of frequency and of power, on airOS 8 and on airOS 6 over HTTP.
- **Needs:** E04.

### E06: Network
- **Owns:** CAP-8. **Moves:** no key result.
- **Delivers:** network modes, management VLAN, LAN and DHCP, PPPoE, port forwarding, firewall, VLANs and bridges.
- **Done when:** UJ-2 runs against the simulator with a change of the management IP, and the program follows the antenna to it.
- **Needs:** E04.

### E07: Services and System settings
- **Owns:** CAP-9. **Moves:** no key result.
- **Delivers:** the Services page, UISP, the device, the date, the accounts and the location.
- **Done when:** each setting is applied with test mode against the simulator, or at once where its web saves at once.
- **Needs:** E04.

### E08: Maintenance
- **Owns:** CAP-10, CAP-11. **Moves:** no key result.
- **Delivers:** firmware update (also downloaded on the uConsole), the antenna's backups, reboot, reset, the support file and first setup.
- **Done when:** UJ-3 runs against the simulator with `--first-setup` and `--fw-update`.
- **Needs:** E04.

### E09: 3.0.0 and the Python retired
- **Owns:** CAP-2 (the 3.0.0 release), CAP-12. **Moves:** grades every key result of O1.
- **Delivers:** airos-tui 3.0.0 on GitHub and crates.io, and the last Python release on PyPI with its notice.
- **Done when:** UJ-4 works, and `emu6` and `emu8` pass against the Rust version.
- **Needs:** E01 to E08.

## Deferred decisions and risks

| ID | Decision or question | Who settles it | Needed by |
|---|---|---|---|
| **OQ-1 — A key result below Passable** | Whether 3.0.0 is held when a key result of O1 is below Passable | The maintainer | The 3.0.0 release (E09) |
| **OQ-2 — The interface library** | Which terminal interface library replaces `dialog` (ratatui or another). **Settled:** ratatui on crossterm (the spine's AD-15) | The architect | Before E03 |
| **OQ-3 — The screens' design** | How the new screens look and fit a small terminal: cutting long texts, showing a text whole, the Linux console's fonts. **Settled:** the [UX system](../ux-system-rust-port/ux-system-rust-port.md) | The UX designer | Before E03 |
| **OQ-4 — How the units are cut** | rust-anything's [decisions D1 to D3](../research/rust-anything-analyze.md#decisions-for-the-user): D1, the app's shape (it reads a TUI as a server); D2, whether error texts must match byte for byte; D3, porting the tangled `airos_tui/`, `device/` and `screens/` as one piece. Also moving `__version__` to `core/`, so `device/` and `screens/` become separate units, and the rule for dict and set order, string offsets and regexes. **Settled:** the spine's AD-1 to AD-9 | The architect | Before E01 |
| **OQ-5 — The HTTPS stack** | Which TLS library; the active scan of E02 already asks airOS 8 webs over HTTPS. **Settled:** rustls with ring (the spine's AD-13 and AD-14), which also opens airOS 6.3.26 over HTTPS ([E03's AD-59](../tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md#ad-59--an-airos-6-over-https-is-an-antenna-like-any-other)) | The architect | Before E02 |
| **OQ-6 — An airOS 6 that only answers over HTTPS** | What the Rust version says and offers when it meets one, and when a change it applies would leave an airOS 6 answering only over HTTPS. **Settled, its first half:** it opens as any other antenna, where rustls can ([E03's AD-59](../tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md#ad-59--an-airos-6-over-https-is-an-antenna-like-any-other)). Open: the change, with E04's first flow | E03, then E04 | Before E03; then E04's first flow |
| **OQ-7 — `emu6` over HTTP** | Can `emu6` serve the real airOS 6.3.26 web over plain HTTP, to test the Rust version? **Settled:** yes, with the two `$SERVER["socket"]` blocks left out of its `lighttpd.conf` (measured on 2026-12-20; E03's AD-60) | E03 | E03 |

**Risks to the whole:**

| Risk | What is done |
|---|---|
| Orders that come from Python's dicts and sets (119 places), string slicing (124) and regexes the `regex` crate lacks make a recorded case differ | The architect sets a rule for each before E01 (OQ-4), and each unit tests non-ASCII text |
| rust-anything records units, not the flows across screens (test mode, following the antenna), and the screens are new | The journeys run end to end against the simulator in each epic's tests, and `emu6` and `emu8` run against the Rust version |
| The reference moves: bug fixes land on `main` during the port | The rule in [Scope](#scope-and-non-goals): each fix is recorded again for the Rust unit it touches |
| A release build takes about 20 minutes on the uConsole | Debug builds while iterating; release builds only for `bench.py` and the releases |

**Milestones:** no dates. The maintainer builds it with agents, epic by epic in the order of the epic map; each epic from E02 on ends in a 0.x pre-release.
