---
type: epic
title: "Binary and discovery"
parent: initiative-rust-port
covers: [E02, CAP-2, CAP-3]
okrs: [OKR-1, OKR-4]
invariants: [INV-1, INV-2, INV-3, INV-4, INV-5, INV-6, INV-7, INV-8, INV-9]
sources: [_bmad-output/initiative-rust-port/initiative-rust-port.md]
companions: []
after: []
refined: false
risk: high
---

# Binary and discovery

## Description

The `airos-tui` binary arrives with `--version`, English and Spanish, the Data folder, the debug log and `--discover`: Ubiquiti discovery, CDP, LLDP and the active scan ([PRD, E02](../../prd-rust-port/prd-rust-port.md#e02-binary-and-discovery)). It gates `core-config`, `core-debuglog`, `core-validation`, `device-network`, `device-limits`, `device-client` and `device-discovery`. It builds `airos-tui-io`: the HTTP client on rustls with ring, the discovery sockets, the Data folder, the debug log and the error enum ([spine, Capability map](../../arch-spine-rust-port/arch-spine-rust-port.md#capability-map)). It ships as the first 0.x on GitHub and crates.io.

## Outcome

The maintainer runs the Rust `airos-tui --discover` in the field (UJ-1's first step) from one static binary that starts in under 50 ms and weighs 15 MB or less (OKR-1, OKR-4 Passable).

## OKRs

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OKR-1 — Start | `airos-tui --version`, median of 20 runs | 593 ms (490 ms on 2026-11-16) | < 50 ms | < 20 ms | < 10 ms | `bench.py` on the uConsole, at each 0.x release and at 3.0.0 | — |
| OKR-4 — Size | The stripped aarch64 `airos-tui` binary (the simulator's binary not counted), against Python 3.10+, `dialog` and the 2.9 MB package | Python 3.10+, `dialog` and the package | ≤ 15 MB | ≤ 8 MB | ≤ 4 MB | `bench.py`, at each release | — |

## Invariants

Every epic inherits the initiative's invariants ([initiative](../../initiative-rust-port.md#invariants)).

- **INV-1 — Same behavior toward the antenna:** The Rust version shall send each antenna the requests, keys and values the Python version sends, on airOS 8 and on airOS 6 over HTTP.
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

- The first 0.x is on GitHub releases as static musl binaries of `airos-tui` and `airos-tui-simulator` for aarch64 and x86_64 with checksums, and on crates.io with every crate it depends on, in dependency order, so that `cargo install airos-tui` installs both binaries (AD-19, AD-20).
- `airos-tui --discover --target 127.0.0.1` lists the simulator's antenna.
- The journals of `--discover --active-scan --target 127.0.0.x` run by the Python and by the Rust version match through this epic's comparison script (AD-12, INV-1).
- Ubiquiti discovery, CDP and LLDP find the simulator's announcements inside a network namespace, with no traffic on the host's networks (INV-3).
- `core-config`, `core-debuglog`, `core-validation`, `device-network`, `device-limits`, `device-client` and `device-discovery` pass `rust-anything gate` (INV-2).
- `bench.py` on the released aarch64 binary measures Start (OKR-1, Passable under 50 ms) and Size (OKR-4, Passable 15 MB or less) and records them with the 0.x; a result below Passable does not hold this epic (OQ-1 decides at 3.0.0).
- `airos-tui-io` creates the Data folder and the backups folder with mode 0700 and its private files with mode 0600, in the Python's formats; every exchange it writes to `debug.log` goes through `core-debuglog`'s redaction; a panic hook writes `last-error.txt` with mode 0600 (INV-4, INV-5, AD-18).

## Boundaries

- Non-goal: the interface, the connection screen, login and the antenna's own Device Discovery (E03).
- Non-goal: the Ubiquiti client and the firmware download (E08).
- Non-goal: a contract for the command line and `--json` with scripts.
- Touch point: `airos-tui-simulator` and its `--journal` — every test of this epic runs against it; owner: epic-simulator-in-rust.
- Touch point: GitHub releases and crates.io — the maintainer publishes the first 0.x.
- Touch point: `.github/workflows/publish.yml` — fails on every Rust release tag, because it checks the tag against the Python's `__version__`; owner: this epic, with the musl release workflow (AD-20).
- Touch point: README.md — its install instructions gain the binary and `cargo install`; owner: this epic.
- Touch point: `airos-tui-io` (the `AirOS` client, the error enum, `Clock`, the Data folder), the journal comparison script and this epic's gated units — consumed by every later epic, first epic-read-only-connection.

## References

- parent — _bmad-output/initiative-rust-port/initiative-rust-port.md, sections OKRs, Capabilities, Invariants
- prd — _bmad-output/initiative-rust-port/prd-rust-port/prd-rust-port.md, section Epic map, E02
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections Capability map, Contract index, Explicitly deferred decisions (AD-10, AD-12, AD-13, AD-14, AD-16, AD-18, AD-20)
- project rules — AGENTS.md

## Notes

- Open question: The release profile's values (`opt-level`, `lto`, `codegen-units`) after `bench.py`; `panic` stays `unwind` (AD-20). Owner: E02's `arch-epic`; at the first 0.x.
- Open question: The message for an antenna whose TLS rustls does not support, which offers its HTTP address (AD-13); OQ-9 informs its wording. Owner: E02's `arch-epic`; at the HTTPS client.
- Open question: Whether a unit that takes another unit's type in its signature (`Config`) records, diffs and gates (AD-3). Owner: E02's `arch-epic`; at the first such unit.
- Open question: `core-config`'s `size` budget (AD-4), about 995 lines; IF a port with its helpers exceeds it, THEN the builder stops and the maintainer decides a `[[size]]` decision. Owner: the maintainer; at `core-config`'s first gate.
- Open question: The contracts this epic defines (Contract index): the journal comparison script, and `airos-tui-io`'s `AirOS` client, error enum and `Clock`. Owner: E02's `arch-epic`.
- Open question: How many CPython-only error texts `--messages` brings on units that take `Config` (AD-5). Owner: E02's `arch-epic`; at `core-config`'s first recording.
- Open question: How this epic receives CDP and LLDP with no `unsafe` in the project's code, with the maintainer's yes; `pnet_datalink`'s promiscuous capture is one choice, and the user sees it (E01's AD-30). Owner: E02's `arch-epic`; at discovery.
- Open question: Whether the simulator serves HTTPS for this epic's TLS tests. Owner: E02's `arch-epic`; at the HTTPS client.
- Waits on epic-simulator-in-rust because: this epic tests against `airos-tui-simulator` and its journal, and inherits E01's AD-21 (patched rust-anything), AD-23 (no `enable` committed), AD-30 (raw frames) and AD-31 (jiff for local time). `record --sandbox` works on the uConsole with bubblewrap.
