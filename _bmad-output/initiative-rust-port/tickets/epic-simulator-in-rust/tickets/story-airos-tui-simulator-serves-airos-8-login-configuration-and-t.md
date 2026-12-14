---
id: 6
type: story
title: "airos-tui-simulator serves airOS 8 login, configuration and test mode"
parent: epic-simulator-in-rust
covers: [E01-REQ-27, E01-REQ-28, E01-REQ-29, E01-REQ-30, E01-REQ-31, E01-REQ-37, E01-REQ-38, E01-REQ-49]
okrs: []
invariants: [INV-1, INV-2, INV-3, INV-4, INV-7, INV-9]
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, airos_simulator/server.py, airos_simulator/device.py, airos_simulator/web8.py, airos_simulator/cli.py, airos_simulator/i18n.py, airos_simulator/data.py, airos_tui/core/i18n.py, tests/_common.py, tests/e2e/e2e.py]
after: [5]
refined: true
hitl: false
risk: high
---

# airos-tui-simulator serves airOS 8 login, configuration and test mode

## Description

`airos-tui-sim` and the `airos-tui-simulator` binary answer airOS 8's login, status, configuration reads and writes, test mode, restarts and moved addresses in the Python's order of checks, with every flag of C1 but `--seed`, C2's journal, jiff for local times (AD-31) and `sim-data`'s helpers (AD-25). With `AIROS_SIM=rust`, the e2e scenarios start the binary through `SIM_CMD`; stories 7 to 12 extend this server and its journal.

## Requirements

The binary:

- **E01-REQ-27 — Second binary:** The `airos-tui` package shall build `airos-tui-simulator` over `airos-tui-sim`, with `required-features = ["simulator"]` and `simulator` on by default.
- **E01-REQ-27.1 — Stands apart:** `airos-tui-sim` shall depend on no workspace crate but `core-i18n`, `sim-data`, `sim-cfgfile` and `sim-frames` (AD-19).
- **E01-REQ-27.2 (INV-7) — Lints:** `airos-tui-sim` and the `airos-tui` package shall pass the spine's Lints convention.

The command line (C1):

- **E01-REQ-28 — Every flag:** `airos-tui-simulator` shall accept each flag of C1 but `--seed`, with the Python simulator's name, type, default, choices and checks.
- **E01-REQ-28.1 — Parsed with lexopt:** `airos-tui-simulator` shall parse its arguments with `lexopt`, with every help and error text from the catalog (AD-16).
- **E01-REQ-29 — Bad command line:** IF its command line is invalid, THEN `airos-tui-simulator` shall exit with code 2, writing argparse's usage line and `<prog>: error: <message>` to standard error.
- **E01-REQ-29.1 — Translated errors:** WHEN the language is Spanish, `airos-tui-simulator` shall write `uso: ` and the Spanish message, as the Python simulator does.
- **E01-REQ-28.2 — Banner:** WHEN it starts serving, `airos-tui-simulator` shall print the Python simulator's banner lines, translated.
- **E01-REQ-28.3 — Verbose:** WHEN started with `-v`, `airos-tui-simulator` shall write one `[sim] …` line per request to standard error, as the Python simulator does.
- **E01-REQ-28.4 (INV-2) — Catalog gate:** WHEN this story adds entries to `core-i18n`'s `es.json`, `rust-anything gate` shall pass on `core-i18n` again.
- **E01-REQ-29.2 — Help:** WHEN given `--help`, `airos-tui-simulator` shall exit with code 0, its output starting with `usage: ` (`uso: `).
- **E01-REQ-29.3 — Loopback only:** IF `--mgmt-ip` does not start with `127.`, THEN `airos-tui-simulator` shall exit with code 2 and C1's message.

The order of checks (the arch-epic's connection flow):

- **E01-REQ-30.1 — HTTP/1.0:** `airos-tui-simulator` shall answer in HTTP/1.0.
- **E01-REQ-30.10 — One request per connection:** `airos-tui-simulator` shall close each connection after one request.
- **E01-REQ-30.12 — Server header:** `airos-tui-simulator` shall send `Server: lighttpd` and a `Date` header with each answer.
- **E01-REQ-30.2 — Other methods:** IF a request's method is neither GET nor POST, THEN `airos-tui-simulator` shall answer `http.server`'s 501 page without taking the device's lock.
- **E01-REQ-30.3 — Lock and tick:** WHEN a GET or POST arrives, `airos-tui-simulator` shall take the device's lock and tick test mode before reading the body.
- **E01-REQ-30.4 — Restarting or moved:** IF the device is restarting or no longer has the address that received the request, THEN `airos-tui-simulator` shall close without answering or reading the body.
- **E01-REQ-30.5 — Unknown path:** IF a request that passed the session checks names a path no handler takes, THEN `airos-tui-simulator` shall answer the simulator's `404 not found`.
- **E01-REQ-30.6 — Form bodies:** `airos-tui-simulator` shall parse a POST body that is not multipart as a query string, whatever its `Content-Type`.
- **E01-REQ-30.7 — JSON:** `airos-tui-simulator` shall write JSON answers with `json.dumps`' defaults, through `sim-data`'s writer.
- **E01-REQ-30.8 — Listeners:** `airos-tui-simulator` shall open one listener per address and port that the device takes.
- **E01-REQ-30.11 — Kept open:** `airos-tui-simulator` shall keep each listener open until it exits.
- **E01-REQ-30.9 (INV-3) — Loopback only:** IF the device takes an address outside 127.0.0.0/8, THEN `airos-tui-simulator` shall open no listener there.

airOS 8:

- **E01-REQ-31 — The paths:** `airos-tui-simulator` shall answer `/`, `/poll.cgi`, `/api/info/public`, `/api/auth`, `/status.cgi`, `/getcfg.cgi`, `/writecfg.cgi`, `/apply.cgi`, `/discard.cgi`, `/test_mode.cgi` and `/reboot.cgi` with the Python simulator's status, headers and body.
- **E01-REQ-31.1 — No session:** IF a protected path comes without a session or with another `X-CSRF-ID`, THEN `airos-tui-simulator` shall answer 403 `{"error": "unauthorized"}`.
- **E01-REQ-31.2 — POST only:** IF a POST-only path comes with another method, THEN `airos-tui-simulator` shall answer the simulator's 404.
- **E01-REQ-31.3 — Test mode:** WHEN changes are applied with test mode, `airos-tui-simulator` shall revert them after `--test-time` seconds unless they are confirmed.
- **E01-REQ-31.4 — Restart:** WHEN changes are applied, `airos-tui-simulator` shall stop answering for `--restart` seconds, as the Python simulator does.
- **E01-REQ-31.5 — Modes:** `airos-tui-simulator` shall build the configuration of `--mode`, `--station` and `--advanced` from `sim-data`'s templates.
- **E01-REQ-31.6 — Moved addresses:** WHEN the management address changes, `airos-tui-simulator` shall listen at the new address, with `--web-follow` and `--dhcp-ip` as the Python simulator applies them.
- **E01-REQ-31.7 — Local time:** `airos-tui-simulator` shall write local times through jiff with the system's zone, as `time.strftime` does (AD-31).

The journal (C2):

- **E01-REQ-37 — One line per request:** WHEN started with `--journal FILE`, `airos-tui-simulator` shall write one C2 `http` line per request it receives.
- **E01-REQ-37.1 — Truncated:** `airos-tui-simulator` shall truncate the journal file when it starts.
- **E01-REQ-37.4 — Flushed:** `airos-tui-simulator` shall flush each journal line after writing it.
- **E01-REQ-37.2 — Order:** `airos-tui-simulator` shall assign `seq` under the journal's lock, after the answer or after closing without one.
- **E01-REQ-37.3 — Unanswered:** WHEN it closes without answering, `airos-tui-simulator` shall journal `answered: false`, `status: null`, empty `form` and `files`, and the declared `Content-Length`, or null, as `body_size`.
- **E01-REQ-38 — Private journal:** `airos-tui-simulator` shall create the journal file with mode 0600 (INV-4).

The e2e switch (C4, process half):

- **E01-REQ-49 — `SIM_CMD`:** WHEN `AIROS_SIM=rust`, `tests/_common.py` shall set `SIM_CMD` to the binary that `AIROS_SIM_BIN` names, by default `rust/target/debug/airos-tui-simulator`.
- **E01-REQ-49.1 — Python by default:** WHEN `AIROS_SIM` is unset or `python`, `tests/_common.py` shall set `SIM_CMD` to the Python simulator.
- **E01-REQ-49.2 — The e2e scenarios:** The e2e scenarios shall start the simulator through `SIM_CMD`.
- **E01-REQ-49.3 — No silent fallback:** IF `AIROS_SIM=rust` and the binary is missing, THEN `tests/_common.py` shall stop the run with a message naming `AIROS_SIM_BIN`.

## Invariants & Boundaries

- Binding invariants: `INV-1` (the journal is how AD-12 proves it), `INV-2` (`core-i18n`'s gate again), `INV-3` (127.0.0.x only), `INV-4` (no secrets in files), `INV-7` (what the compiler checks), `INV-9` (two languages).
- Must not change: the Python simulator, and the e2e scenarios' steps; only the command that starts the simulator changes.
- Out: the other airOS 8 paths (stories 7 and 8), airOS 6 (story 9), discovery and announcements (story 10), `--seed` (story 11), the control API and the shim (story 12).
- Must not change: Rust tests that start the simulator in-process use 127.0.0.160 to 127.0.0.199, which no Python suite uses.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-27 | `cargo build -p airos-tui`; then `cargo build -p airos-tui --no-default-features --bin airos-tui-simulator` | Builds; then Cargo refuses, naming feature `simulator` | Shell |
| E01-REQ-27.1, E01-REQ-28.1 | `cargo tree -p airos-tui-sim --depth 1` | Only `core-i18n`, the three `sim-*` units and external crates, `lexopt` among them; no `clap` | Shell |
| E01-REQ-27.2 | `cargo clippy --workspace --all-targets -- -D warnings`; the crate roots | Passes; each root carries `#![forbid(unsafe_code)]` | Shell, and CI |
| E01-REQ-28.2, E01-REQ-28.3 | Start both simulators with `--mode router -v --lang es`, one request | The same banner lines; one `[sim]` line each | Script |
| E01-REQ-28.4 | `rust-anything gate` on `core-i18n` | Passes | Gate |
| E01-REQ-28, E01-REQ-29, E01-REQ-29.1 | `--airos 7`, `--port x`, `--mode foo`, an unknown flag; each with `--lang en` and `--lang es`, `COLUMNS=80` | Exit code 2 and the `error:` line of the Python's `airos-tui-simulator` console script, in each language | Script comparing both simulators |
| E01-REQ-29.2 | `--help`, `--lang es --help` | Exit 0; `usage: `, `uso: ` | Shell |
| E01-REQ-29.3 | `--mgmt-ip 10.0.0.1` | Exit 2 with C1's message | Shell |
| E01-REQ-30.2 | `PUT /` | 501, `http.server`'s page | `cargo test` |
| E01-REQ-30.5 | `GET /nothing` with a logged-in airOS 8 session | `404 not found` | `cargo test` |
| E01-REQ-31.1 | `GET /nothing` without a session | 403 `{"error": "unauthorized"}` | `cargo test` |
| E01-REQ-30.9 | Apply a management address of 192.0.2.5 | No listener at 192.0.2.5 | `cargo test`, `ss -ltn` |
| E01-REQ-30.12 | Any answer | `Server: lighttpd` and a `Date` header | `cargo test` |
| E01-REQ-31.7 | `TZ=America/Argentina/Buenos_Aires`, `/status.cgi` from both simulators at once | The same local time, to the second | Script |
| E01-REQ-30.4, E01-REQ-37.3 | A request while restarting | Closed with no answer; journal line `answered: false` | `cargo test` |
| E01-REQ-31.1 | `GET /status.cgi` without a session | 403 `{"error": "unauthorized"}` | `cargo test` |
| E01-REQ-31.3, E01-REQ-31.4 | Apply with test mode, wait past `--test-time` | Unanswered for `--restart` s; then the previous configuration | `cargo test` |
| E01-REQ-31.6 | Apply a new management IP | Answers at the new address | `cargo test`, e2e network scenario |
| E01-REQ-37, E01-REQ-37.1, E01-REQ-37.4, E01-REQ-38 | An old `FILE`; `--journal FILE` and three requests, read after each | Three lines, `seq` 1 to 3, each there at once; mode 600 | `cargo test`, `stat` |
| E01-REQ-49 to E01-REQ-49.3 | `AIROS_SIM=rust` with and without the binary | The e2e scenarios start it; without it, the run stops naming `AIROS_SIM_BIN` | Battery |
| E01-REQ-31 | `AIROS_SIM=rust python3 -u tests/run.py --e2e` | The scenarios that use only this story's paths pass | Battery; the plan lists them |

Verify: with `AIROS_SIM=rust`, the e2e scenarios that use only this story's paths pass; bad command lines give the Python simulator's exit code and `error:` message, in argparse's layout, in English and Spanish; a PUT gets the 501 page, an unknown path with a session the 404, and a request while restarting is closed unanswered and journaled `answered: false`; the journal file has mode 600.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust.md, sections Requirements (E01-REQ-27 to E01-REQ-31, E01-REQ-37, E01-REQ-38, E01-REQ-49), Notes
- architecture — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, sections Codebase grounding (HTTP behavior to keep), Component and state flows, Invariants and decisions (AD-22, AD-25, AD-31)
- contract — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, sections simulator_cli (C1), journal (C2), suites_switch (C4)
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections Invariants and decisions (AD-12, AD-16, AD-19), Consistency conventions (Tests)

## Notes

- Decision: 2026-12-13 — Extra check for this high-risk story: run the e2e network scenario with `AIROS_SIM=rust` and compare its journal with the Python simulator's, by hand, ignoring `seq`, `t` and `peer`.
- Decision: 2026-12-13 — The flags whose effect a later story brings are accepted and checked here: `--fw-update`, `--first-setup`, `--factory-password`, `--no-setup-wizard`, `--emergency` (story 7); `--airview-period` (story 8); `--airos 6` (story 9); `--discovery`, `--announce`, `--announce-every` (story 10); `--control`, `--bind`, `--sim-passwords` (story 12).
- Decision: 2026-12-13 — `Server` carries `lighttpd` alone: Python's `http.server` adds its interpreter's version, which airos-tui never reads. Story 11's recording holds `Date` and that version as wildcards. The maintainer left this call to the PO.
- Decision: 2026-12-13 — The help of `--journal`, `--control`, `--bind` and `--sim-passwords` goes only in `core-i18n`'s `es.json`, and `core-i18n`'s gate runs again locally (epic Notes).
- Each new member crate of rust/ (airos-tui-sim first) declares [lints] workspace = true: rust/Cargo.toml's workspace lints (forbid unsafe_code, the five clippy denies) reach only members that opt in (story 2's review, Q1).
- core-i18n (story 3): its gate fails `runtime` when a recorded `N_` value appears verbatim in the embedded `locales/es.json`; the recording uses made-up non-ASCII texts for that reason. A Rust-only entry added here reruns that gate (E01-REQ-24.1); if it trips `runtime`, change `rust/units/core-i18n/inputs.jsonl`, never the check. C6 is `airos_tui_core_i18n::port::catalog`, `repr` is `port::repr::repr`; a test msgid with no entry goes through a variable, since `rust/airos-tui/tests/catalog.rs` reads every literal passed to `tr(` or `n_(`.
- From story 1.4: tables::cc (the _cc port) reads an int beyond i64 as 0, so web8's `_cc(...) or 484` must tell the two apart through py::py_int_of; and py.rs has no floor // or % helper (RULES.md, Numbers): sim-data's divisors are positive constants, where div_euclid is floor, so add one when native code divides by a variable (ZeroDivisionError reads 'integer division or modulo by zero' on Python 3.12, 'division by zero' on 3.15).
- From story 1.4's walkthrough: sim-data's regdomain_v8 and regdomain_v6 take cc as i64 (the bridge's type), while web8.py:85-89,132 and web6.py:56 pass text and rely on _cc inside: native callers apply tables::cc first and pass 484 where Python uses the default. PASSWORD_RE (web8.py:115,351; device.py:202,368) and BACKUP_PART_RE are not in sim-data: their callers port them as native code.
- From story 1.4's code review: the int beyond i64 at web8.py:85 is reachable: a restored backup with a 20-digit radio.countrycode is not validated (device.py upload_backup/apply_backup), and Python then answers ccode with the big int and rd []; tables::cc gives 0, so port that line through py::py_int_of and write the big int's digits (deferred-work.md).
- From story 1.5: native code reads system.cfg with sim-cfgfile's cfg::parse (a plain ordered map; the parse_cfg export escapes marker-like keys for the bridge, through sim-data's new py::escaped), hashes with sim_hash and looks a hash up with passwords::password_of; frames come from sim-frames' cdp_frame and lldp_frame, LLDP_TRUE in its port::frames. sim-data's size is now 1,081 of about 1,211.
