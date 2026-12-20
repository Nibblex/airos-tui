---
type: initiative
title: "airos-tui in Rust"
okrs: [OKR-1, OKR-2, OKR-3, OKR-4]
sources: [_bmad-output/initiative-rust-port/prd-rust-port/prd-rust-port.md, _bmad-output/initiative-rust-port/brief-rust-port/brief-rust-port.md]
companions: [_bmad-output/initiative-rust-port/prd-rust-port/prd-rust-port.md, _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, _bmad-output/initiative-rust-port/ux-system-rust-port/ux-system-rust-port.md]
risk: high
---

# airos-tui in Rust

## Description

airos-tui 2.1.1 is rewritten in Rust as one executable with its own terminal interface in English and Spanish, for Linux on aarch64 and x86_64, plus a second binary, `airos-tui-simulator`. rust-anything proves the port one unit at a time against the Python version ([PRD](prd-rust-port/prd-rust-port.md), [brief](brief-rust-port/brief-rust-port.md), [architecture spine](arch-spine-rust-port/arch-spine-rust-port.md)). When this initiative completes, airos-tui 3.0.0 does everything 2.1.1 does toward airOS 8 antennas and toward airOS 6 antennas over plain HTTP. The last Python release on PyPI then points users to the Rust version, and the Python version is retired.

## Outcome

The maintainer configures airOS 8 and airOS 6 antennas from the uConsole with one Rust binary that sends each antenna what the Python version sends (INV-1), and that is lighter and faster than the Python (O1: OKR-1 to OKR-4).

## OKRs

O1 — Lighter and faster than the Python version; the maintainer grades it on the uConsole. The baseline is the Python version on the uConsole, measured on 2026-12-12 with Python 3.15.3 on `rust-port` at `ded6212` (the code of 2.1.1), against the simulator on 127.0.0.x. [tests/bench/bench.py](../../tests/bench/bench.py) takes every measure. For OKR-2 and OKR-3, its session connects to the airOS 8 simulator, then shows 60 s of graphs, 60 s of airView's waveform and 60 s of its waterfall.

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Children |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OKR-1 — Start | `airos-tui --version`, median of 20 runs | 593 ms (490 ms on 2026-11-16) | < 50 ms | < 20 ms | < 10 ms | `bench.py` on the uConsole, at each 0.x release and at 3.0.0 | E02; graded by E09 |
| OKR-2 — Memory | Peak resident memory (VmHWM) of the program's process in the session | 34 MB (31 MB once connected) | ≤ 15 MB | ≤ 8 MB | ≤ 4 MB | `bench.py` on the uConsole, at each release from E03 on | E03; graded by E09 |
| OKR-3 — Live CPU | Mean CPU of the program's process over each 60 s airView window (waveform, then waterfall), as a share of the Python version's; each window must meet the band | Waveform 14.7 %, waterfall 14.8 % of one core | ≤ 50 % of the Python's (about 7.4 % of one core) | ≤ 20 % of the Python's (about 2.9 %) | ≤ 10 % of the Python's (about 1.5 %) | `bench.py` on the uConsole, at each release from E03 on; the graphs (0.6 % today) are reported, not graded | E03; graded by E09 |
| OKR-4 — Size | The stripped aarch64 `airos-tui` binary (the simulator's binary not counted), against Python 3.10+, `dialog` and the 2.9 MB package | Python 3.10+, `dialog` and the package | ≤ 15 MB | ≤ 8 MB | ≤ 4 MB | `bench.py`, at each release | E02; graded by E09 |

Counter-metrics, with their owners:

- **Same refresh rate** (for OKR-3): the live screens read as each web reads: status every 1 s with its last 120 points; airView every 800 ms, or 400 ms when nothing was new, with its last 24 reads. Owner: E03.
- **Nothing left out** (for OKR-2 and OKR-4): 3.0.0 does everything 2.1.1 does, except HTTPS toward a web with no TLS that rustls speaks. Owners: E03 to E08 for their parts; E09 checks the whole.
- **Time to the connection screen** (for OKR-1): `bench.py` measures it as the median of 20 runs; it shall not be slower than the Python's 600 ms. Owner: E03, which builds the connection screen; E09 grades it.

## Capabilities

| ID | Capability | Owning Children | OKRs Moved |
| --- | --- | --- | --- |
| CAP-1 | Simulated antenna: a fake airOS 8 and airOS 6 antenna for the tests and for trying the program | E01 | — (the bench of OKR-2 and OKR-3) |
| CAP-2 | The binary and its release: command line, languages, data folder, binaries and crate | E02, E09 | OKR-1, OKR-4 |
| CAP-3 | Discovery: Ubiquiti discovery, CDP, LLDP, the active scan, and the web's Device Discovery run by the antenna | E02, E03 | — |
| CAP-4 | Connection: the connection screen, recent devices, login and the session | E03 | OKR-2 |
| CAP-5 | Live monitoring: status, stations, graphs, alignment, airView, site survey and the network tools | E03 | OKR-2, OKR-3 |
| CAP-6 | Safe apply: pending changes, safe writes (the configuration read again before writing), test mode, following the antenna, the local backup, and searching and editing any configuration key | E04 | — |
| CAP-7 | Wireless settings: the quick settings (name, SSID, WPA2 key, power) and the Wireless section | E04, E05 | — |
| CAP-8 | Network settings: network modes, management VLAN, LAN and DHCP, PPPoE, port forwarding, firewall, VLANs and bridges | E06 | — |
| CAP-9 | Services and system settings: the Services page, UISP, the device, the date, the accounts and the location | E07 | — |
| CAP-10 | Maintenance: firmware update, the antenna's backups, reboot, reset and the support file | E08 | — |
| CAP-11 | First setup: an airOS 8.7.x just reset and airOS 6.3's first login | E08 | — |
| CAP-12 | Leaving the Python version: the last PyPI release's notice and the Python version retired | E09 | — (E09 grades all of O1) |

CAP-6 to CAP-11 move no key result of O1; INV-1 and the counter-metric "Nothing left out" check them.

### Epic map

The epics go in this order. Each one from E02 on ends in a 0.x pre-release that the maintainer uses in the field.

| ID | Epic | Owns | Done when (PRD) |
| --- | --- | --- | --- |
| E01 | Simulator in Rust | CAP-1 | Its units pass `rust-anything gate` against the Python simulator, and the Python suites pass against it. |
| E02 | Binary and discovery | CAP-2, CAP-3 | The first 0.x release is on GitHub, with a `rust-v` tag, and `airos-tui --discover --target 127.0.0.1` lists the simulator's antenna. |
| E03 | Read-only connection | CAP-4, CAP-5, the antenna's own discovery (CAP-3) | UJ-1 runs against the simulator, and the maintainer then walks it in the field. |
| E04 | Writing with test mode | CAP-6, the quick settings (CAP-7) | UJ-2 runs against the simulator with a quick setting, through keep, revert and a timed-out test. |
| E05 | Wireless | CAP-7 | UJ-2 runs against the simulator with a change of frequency and of power, on airOS 8 and on airOS 6 over HTTP. |
| E06 | Network | CAP-8 | UJ-2 runs against the simulator with a change of the management IP, and the program follows the antenna to it. |
| E07 | Services and System settings | CAP-9 | Each setting is applied with test mode against the simulator, or at once where its web saves at once. |
| E08 | Maintenance | CAP-10, CAP-11 | UJ-3 runs against the simulator with `--first-setup` and `--fw-update`. |
| E09 | 3.0.0 and the Python retired | CAP-2 (the 3.0.0 release), CAP-12 | UJ-4 works, and `emu6` and `emu8` pass against the Rust version. |

## Invariants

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

## Done when

- airos-tui 3.0.0 is on GitHub releases and crates.io, the last Python release on PyPI carries its notice, and UJ-4 works with the user's recent devices and backups intact (CAP-12, INV-5).
- `emu6` and `emu8` pass against the Rust version, and UJ-1 to UJ-5 run against `airos-tui-simulator` with request journals that match the Python version's (INV-1).
- Every unit passes `rust-anything gate` and ships without its bindings; every product and unit crate has no `unsafe` and passes clippy with `-D warnings` (INV-2, INV-7).
- `bench.py` grades OKR-1 to OKR-4 on the released 3.0.0 aarch64 binary at Passable or better, with every counter-metric held; below Passable, the maintainer decides per OQ-1.

## Boundaries

- Non-goal: HTTPS toward a web with only TLS 1.0 or older ciphers: the program says so and offers its HTTP address (AD-13); the last Python 2.x release on PyPI stays the tool for it. This narrows the brief. airOS 6.3.26 speaks TLS 1.2 and is in (PRD 1.6.0).
- Non-goal: Windows and macOS, until after v1.
- Non-goal: new features toward the antennas, until v1 matches the Python version.
- Non-goal: a contract with scripts for the command line and the `--json` output.
- Non-goal: the Rust version on PyPI; PyPI stays at the last Python release.
- Touch point: the `main` branch — takes bug fixes only during the port, and each fix is recorded again for the Rust unit it touches; owner: the epic that holds that unit.
- Touch point: `airos_tui/__init__.py`, `pyproject.toml` and AGENTS.md — `__version__` moves to `airos_tui/core/version.py` (AD-7); owner: E01.
- Touch point: `airos_tui/locales/es.json` — seeds the Rust catalog; a msgid that a fix on `main` changes is changed in both (AD-17); owner: E01.
- Touch point: the Python suites under `tests/` — run against the Rust simulator; owner: E01.
- Touch point: `tests/bench/bench.py` — measures every key result; E03 adds the steps through the new live screens; owner: E03.
- Touch point: `tests/emu/` (`emu6`, `emu8`) — E03 runs `emu6` against the Rust version, over HTTP and over HTTPS (E03's AD-60); E09 runs both.
- Touch point: Ubiquiti's update server — called only when the user asks (INV-8); owner: E08.
- Touch point: GitHub releases — the first 0.x in E02, with a `rust-v` tag, and 3.0.0 in E09; crates.io — 3.0.0 in E09, and nothing before (AD-20); the maintainer publishes.
- Touch point: PyPI — the last Python release with its notice; owner: E09; the maintainer publishes.
- Touch point: `.github/workflows/` — `tests.yml` gets the Rust CI jobs (owner: E01). `publish.yml` runs on every published GitHub release: it fails on a `v` tag that is not the Python's `__version__`, and builds nothing for a Rust one, `rust-v` (E02, with the musl release workflow of AD-20).
- Touch point: README.md — its install instructions change with the first 0.x (E02) and with 3.0.0 (E09).
- Touch point: docs/design.md — where AGENTS.md says a deviation from a web is recorded, and the Data folder's contract (Contract index); owner: the epic that deviates, E02 for the Data folder.

## References

- prd — _bmad-output/initiative-rust-port/prd-rust-port/prd-rust-port.md, sections OKRs, Invariants, Capabilities Matrix, Epic map, Deferred decisions and risks
- brief — _bmad-output/initiative-rust-port/brief-rust-port/brief-rust-port.md, section Success criteria
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections Capability map, Contract index, Explicitly deferred decisions (AD-1 to AD-20)
- ux — _bmad-output/initiative-rust-port/ux-system-rust-port/ux-system-rust-port.md, with its EXPERIENCE.md (behavior) and DESIGN.md (look)
- research — _bmad-output/initiative-rust-port/research/rust-anything-analyze.md
- project rules — AGENTS.md
- project wiki — .wiki/pages/sintesis/port-rust.md

## Notes

- Decision: 2026-12-13 — The epics are adopted verbatim from the PRD's Epic map, E01 to E09 in that order. The PRD and the spine are final and not reopened: one rust-anything unit per Python module, the code in the unit crates, rustls with ring, ratatui, and the simulator as a second binary.
- Decision: 2026-12-13 — The spine settled the PRD's OQ-2 (AD-15), OQ-4 (AD-1 to AD-9) and OQ-5 (AD-13, AD-14).
- Decision: 2026-12-13 — E06 waits on E05 as well as E04, because its LAN DHCP, port forwarding, firewall, VLANs and bridges use `device-dhcp`, `device-firewall`, `device-advnet` and `device-radio`, which E05 gates (spine's Capability map; `screens/router.py`, `network.py:21-22`, `network_advanced.py:11-16`). The PRD lists E04 only; the order does not change.
- Decision: 2026-12-13 — E05 to E08 share `airos-tui-flows` and the `airos-tui` crate, and E07 and E08 also share the System page. They run one at a time in the Epic map's order, as the PRD's milestones say, so their `after` names only real prerequisites.
- Source conflict: The spine's Capability map ports `device-radio` in E05. AD-1 ports a unit in the first epic that needs one of its functions. E04's apply review needs `radio_on` to warn that the radio turns off (`airos_tui/screens/apply.py:14`, `:383`), and porting `device-radio` pulls in `device-advnet`, `device-dhcp` and `device-firewall`. Owner: the maintainer, before E04's first flow.
- Decision: 2026-12-13 — A 0.x whose key result falls below Passable does not hold its epic open: each 0.x measures and records the key results, and the maintainer decides only at 3.0.0 (OQ-1).
- Decision: 2026-12-17 — Nothing goes to crates.io before 3.0.0: the 0.x are GitHub releases with `rust-v` tags (the maintainer; AD-20, E02's AD-45). This replaces the "and crates.io" of the PRD's Epic map for E02, corrected in its 1.5.1 (2026-12-19).
- Open question: OQ-1 — whether 3.0.0 is held when a key result of O1 is below Passable; owner: the maintainer; needed by E09.
- Decision: 2026-12-20 — OQ-3, the screens' design, is settled by the [UX system](ux-system-rust-port/ux-system-rust-port.md) (Sally, with the maintainer). It no longer blocks E03.
- Decision: 2026-12-20 — airOS 6 over HTTPS is in v1 where rustls opens its TLS, promised on airOS 6.3.26 (the maintainer; PRD 1.6.0, E03's AD-59). It settles OQ-6's first half, and answers OQ-8: that web speaks TLS 1.2. OQ-7 is settled too: `emu6` serves it over plain HTTP (E03's AD-60).
- Open question: OQ-6, its second half — what a change does when it would leave an airOS 6 answering only over HTTPS; owner: E04's `arch-epic`; needed by its first flow.
- Open question: OQ-9 — TLS on airOS 8 releases older than 8.7.25; owner: the maintainer, from a local image with no real device; needed by E02 to word AD-13's message, not blocking.
