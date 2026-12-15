---
id: 8
type: story
title: "airos-tui-simulator serves airOS 8 live and network pages"
parent: epic-simulator-in-rust
covers: [E01-REQ-28, E01-REQ-32]
okrs: []
invariants: [INV-3, INV-7]
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, airos_simulator/device.py, airos_simulator/web8.py, airos_simulator/data.py]
after: [7]
refined: true
hitl: false
risk: medium
---

# airos-tui-simulator serves airOS 8 live and network pages

## Description

The Rust simulator serves the rest of airOS 8 as the Python one does: the tools, airView, the site survey, the station kick, the firewall, port forwarding, DHCP and PPPoE listings, the country, UISP and the warnings. With it, every airOS 8 path of the Python simulator is in Rust; it extends story 6's server and journal.

## Requirements

- **E01-REQ-32.7 — Tools:** `airos-tui-simulator` shall answer `/pingtest_action.cgi`, `/api/traceroute`, `/sptest_action.cgi`, `/ipscan.cgi` and `/discovery.cgi` with the Python simulator's status, headers and body.
- **E01-REQ-32.8 — Live data:** `airos-tui-simulator` shall answer `/airviewdata.cgi`, `/survey.json.cgi` and `/stakick.cgi` as the Python simulator does.
- **E01-REQ-32.9 — airView data:** `airos-tui-simulator` shall build airView's answers from `sim-data`'s `airview_payload`, one frame every `--airview-period` seconds.
- **E01-REQ-32.10 — Network listings:** `airos-tui-simulator` shall answer `/api/firewall/user-rules`, `/api/firewall/port-forward`, `/api/dhcp-server/leases`, `/api/pppoe/info` and `/api/pppoe/restart` as the Python simulator does.
- **E01-REQ-32.11 — Country, UISP, warnings:** `airos-tui-simulator` shall answer `/api/regdomain`, `/api/regdomain/country`, `/api/unms/enable`, `/api/unms/disable`, `/api/warnings` and `/api/warnings/dismiss` as the Python simulator does.
- **E01-REQ-32.12 — No real network:** The simulated tools shall send nothing to the addresses they name (INV-3).
- **E01-REQ-32.15 (INV-7) — Lints:** The code this story adds shall pass the spine's Lints convention.
- **E01-REQ-28 — Its flag takes effect:** `airos-tui-simulator` shall apply `--airview-period` as the Python simulator does.

## Invariants & Boundaries

- Binding invariants: `INV-3` (no traffic to real devices or networks), `INV-7` (what the compiler checks).
- Must not change: stories 6 and 7's paths, order of checks and journal.
- Out: airOS 6 (story 9), the discovery responder and announcements (story 10).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-32.7, E01-REQ-32.12 | Inside `unshare -rn`: a ping, a traceroute and an IP scan of 192.0.2.1 | The Python simulator's answers; no packet beyond loopback | `cargo test` in a namespace |
| E01-REQ-32.8, E01-REQ-32.9, E01-REQ-28 | `--airview-period 0.5`: reads at least 0.5 s apart, then two within 0.5 s | Frames n+1, n+2…; the second close read repeats the last frame | `cargo test` |
| E01-REQ-32.10 | Router mode with port forwarding and DHCP leases | The Python simulator's listings | `cargo test` |
| E01-REQ-32.11 | Change the country; enable and disable UISP; dismiss a warning | The Python simulator's answers | `cargo test` |
| E01-REQ-32.15 | `cargo clippy --workspace --all-targets -- -D warnings` | Passes | Shell, and CI |
| E01-REQ-32.7 to E01-REQ-32.11 | `AIROS_SIM=rust python3 -u tests/run.py --e2e` | The tools, airView, graphs, PPPoE and network scenarios pass | Battery |

Verify: with `AIROS_SIM=rust`, the e2e scenarios of the tools, airView, graphs, PPPoE and the network pages pass, as they do against the Python simulator.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust.md, sections Requirements (E01-REQ-28, E01-REQ-32)
- architecture — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, sections Codebase grounding, Invariants and decisions (AD-22, AD-26)
- contract — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, section simulator_cli (C1)

## Notes

- From story 1.7: /api/warnings and /api/warnings/dismiss (E01-REQ-32.11) are already served in rust/crates/airos-tui-sim (web8.rs), because story 1.7's emergency scenario needs them; check them here, do not port them again. Maintenance (backups, firmware, first setup, reset, pwd, provmode, support file) is in device.rs and support.rs; regexes go through the regex crate (rust/RULES.md).
