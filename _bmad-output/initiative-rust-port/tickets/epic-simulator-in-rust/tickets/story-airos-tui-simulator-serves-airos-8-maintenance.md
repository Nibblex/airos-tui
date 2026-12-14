---
id: 7
type: story
title: "airos-tui-simulator serves airOS 8 maintenance"
parent: epic-simulator-in-rust
covers: [E01-REQ-28, E01-REQ-32]
okrs: []
invariants: [INV-3, INV-7]
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, airos_simulator/device.py, airos_simulator/web8.py, airos_simulator/cli.py]
after: [6]
refined: true
hitl: false
risk: medium
---

# airos-tui-simulator serves airOS 8 maintenance

## Description

The Rust simulator serves airOS 8's maintenance as the Python one does: the configuration backups, the firmware's upload, check, download and flash, first setup and the factory password, reset, provisioning mode, the password change, emergency mode and the support file. It extends story 6's server and journal.

## Requirements

- **E01-REQ-32.1 — The paths:** `airos-tui-simulator` shall answer `/cfg.cgi`, `/cfgupl.cgi`, `/fwupl.cgi`, `/fwflash.cgi`, `/reset.cgi`, `/pwd.cgi`, `/api/provmode` and `/support.cgi` with the Python simulator's status, headers and body.
- **E01-REQ-32.2 — Firmware from Ubiquiti, simulated:** `airos-tui-simulator` shall answer `/api/fw/update-check`, `/api/fw/download`, `/api/fw/download-progress`, `/api/fw/download-eula` and `/changelog.md` as the Python simulator does.
- **E01-REQ-32.3 — First setup:** WHEN the device waits for its first setup, `airos-tui-simulator` shall answer `/api/info/public` and `/api/auth`'s setup form as the Python simulator does.
- **E01-REQ-32.4 — Backups:** `airos-tui-simulator` shall write and read backups with `sim-cfgfile`'s `cfg_text`, `parse_cfg` and `sim_hash`, so `SIM_PASSWORDS` knows each backup's password.
- **E01-REQ-32.5 — Support file:** `airos-tui-simulator` shall answer `/support.cgi` with a gzip tar holding the Python simulator's member names and contents.
- **E01-REQ-32.6 — Flash:** WHEN a firmware is flashed, `airos-tui-simulator` shall wait the device's `flash_delay`, then restart with the new version, as the Python simulator does.
- **E01-REQ-32.13 (INV-3) — Ubiquiti simulated:** The simulated update check, download and release notes shall send nothing beyond 127.0.0.0/8.
- **E01-REQ-32.14 (INV-7) — Lints:** The code this story adds shall pass the spine's Lints convention.
- **E01-REQ-28 — Their flags take effect:** `airos-tui-simulator` shall apply `--fw-update`, `--first-setup`, `--factory-password`, `--no-setup-wizard` and `--emergency` as the Python simulator does.
- **E01-REQ-28.1 — `--fw-update` checks:** IF `--fw-update` comes with `--airos 6` or an unusable value, THEN `airos-tui-simulator` shall exit with code 2 and the Python simulator's message.

## Invariants & Boundaries

- Binding invariants: `INV-3` (127.0.0.x only; no request leaves for Ubiquiti), `INV-7` (what the compiler checks).
- Must not change: story 6's paths, order of checks and journal.
- Out: the live and network pages (story 8), airOS 6 (story 9).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-32.1, E01-REQ-32.4 | Download a backup, upload it to a second simulator | Same answers as the Python's; the second logs in with the first's password | `cargo test` |
| E01-REQ-32.2, E01-REQ-28 | `--fw-update v8.7.20`, then the check, download and progress | The Python simulator's answers | `cargo test`, e2e firmware check scenario |
| E01-REQ-32.6 | Upload and flash a firmware | Unanswered during the flash; then the new version in `/status.cgi` | `cargo test`, e2e firmware scenario |
| E01-REQ-32.3 | `--first-setup`, then the setup form | The Python simulator's answers; the device set up | e2e first setup scenario |
| E01-REQ-32.5 | `GET /support.cgi` | A gzip tar with the Python's members and contents | `cargo test` |
| E01-REQ-28.1 | `--airos 6 --fw-update v8.7.20`; `--fw-update nonsense` | Exit 2 with the Python's messages | Shell |
| E01-REQ-28 | `--factory-password`; `--no-setup-wizard`; `--emergency 0` | The Python simulator's login, setup and emergency answers | `cargo test` |
| E01-REQ-32.13 | The update check, download and release notes inside `unshare -rn` | The Python's answers; no packet beyond loopback | `cargo test` in a namespace |
| E01-REQ-32.14 | `cargo clippy --workspace --all-targets -- -D warnings` | Passes | Shell, and CI |
| E01-REQ-32.1 | `AIROS_SIM=rust python3 -u tests/run.py --e2e` | The maintenance, firmware, fwcheck, firstsetup and emergency scenarios pass | Battery |

Verify: with `AIROS_SIM=rust`, the e2e scenarios of backups, firmware update and check, first setup, reset and emergency mode pass, as they do against the Python simulator.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust.md, sections Requirements (E01-REQ-28, E01-REQ-32)
- architecture — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, sections Codebase grounding, Stack (flate2, tar, md-5), Invariants and decisions (AD-22, AD-25)
- contract — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, section simulator_cli (C1)

## Notes

- From story 1.6: with AIROS_SIM=rust every e2e apply takes airos-tui's fallback branch of _safety_backup (screens/apply.py:289 → screens/system.py:740-750) because GET /cfg.cgi answers 404 until this story; once /cfg.cgi is served, rerun v8, power, network, access, system, advnet, wireless, date and vlan with AIROS_SIM=rust. The simulator's native code lives in rust/crates/airos-tui-sim (web8.rs's dispatcher tables V8 open/any/post/only-if; device.rs holds every Device field with the Python's defaults); --first-setup and --factory-password are accepted, their effect is this story's.
