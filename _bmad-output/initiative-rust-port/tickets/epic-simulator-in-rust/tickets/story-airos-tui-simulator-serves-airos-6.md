---
id: 9
type: story
title: "airos-tui-simulator serves airOS 6"
parent: epic-simulator-in-rust
covers: [E01-REQ-28, E01-REQ-33]
okrs: []
invariants: [INV-7]
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, airos_simulator/device.py, airos_simulator/web6.py]
after: [8]
refined: true
hitl: false
risk: medium
---

# airos-tui-simulator serves airOS 6

## Description

The Rust simulator serves airOS 6 as the Python one does: its login and per-request sessions, its pages, apply and discard, the country change and PPPoE. It extends story 6's server and journal; story 11 seeds its session draws.

## Requirements

- **E01-REQ-28 — Its flag takes effect:** WHEN started with `--airos 6`, `airos-tui-simulator` shall serve airOS 6 instead of airOS 8.
- **E01-REQ-33 — The paths:** WHEN started with `--airos 6`, `airos-tui-simulator` shall answer `/`, `/index.cgi`, `/login.cgi`, `/poll.cgi`, `/status.cgi`, `/cfg.cgi`, `/getboardinfo.sh` and `/system.cgi` with the Python simulator's status, headers and body.
- **E01-REQ-33.1 — Changes:** `airos-tui-simulator` shall answer airOS 6's `/apply.cgi`, `/discard.cgi`, `/reboot.cgi`, `/regdomain_by_country.cgi`, `/cc_change.cgi` and `/pppinfo.cgi` as the Python simulator does.
- **E01-REQ-33.2 — Sessions:** WHEN a request comes without a known session cookie, `airos-tui-simulator` shall draw a new session id, then a form token, as the Python simulator does.
- **E01-REQ-33.3 — Login redirect:** WHEN a login succeeds, `airos-tui-simulator` shall redirect to the form's `uri`, or to `/index.cgi` without one.
- **E01-REQ-33.4 — Unknown cookie:** IF a path other than `/login.cgi` and `/poll.cgi` comes without a known session cookie, THEN `airos-tui-simulator` shall answer 302 to `/cookiechecker?uri=<path>`, setting the new cookie.
- **E01-REQ-33.6 — Not logged in:** IF a known session that has not logged in asks for another path, THEN `airos-tui-simulator` shall answer 302 to `/login.cgi?uri=<path>`.
- **E01-REQ-33.7 (INV-7) — Lints:** The code this story adds shall pass the spine's Lints convention.
- **E01-REQ-33.5 — Over HTTP only:** `airos-tui-simulator` shall serve airOS 6 over plain HTTP, as the PRD's scope says.

## Invariants & Boundaries

- Binding invariants: `INV-7` (what the compiler checks).
- Must not change: the airOS 8 paths of stories 6 to 8.
- Out: HTTPS, which E02 decides; `--seed`, which story 11 adds.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E01-REQ-33.2, E01-REQ-33.4 | `GET /status.cgi` with no cookie | 302 to `/cookiechecker?uri=/status.cgi`, with a new session cookie | `cargo test` |
| E01-REQ-33.6 | `GET /status.cgi` with that cookie, not logged in | 302 to `/login.cgi?uri=/status.cgi` | `cargo test` |
| E01-REQ-33.3 | `POST /login.cgi` with good credentials and `uri=/status.cgi`; then without `uri` | Redirect to `/status.cgi`; then to `/index.cgi` | `cargo test` |
| E01-REQ-33.1 | Change a value, apply; change one, discard | The Python simulator's pages; the configuration applied, then kept | `cargo test` |
| E01-REQ-28, E01-REQ-33 | `AIROS_SIM=rust python3 -u tests/run.py --e2e` | The airOS 6 scenario passes | Battery |
| E01-REQ-33.7 | `cargo clippy --workspace --all-targets -- -D warnings` | Passes | Shell, and CI |

Verify: with `AIROS_SIM=rust`, the airOS 6 e2e scenario passes, as it does against the Python simulator.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust.md, sections Requirements (E01-REQ-28, E01-REQ-33)
- architecture — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, sections Codebase grounding (randomness), Invariants and decisions (AD-22)
- prd — _bmad-output/initiative-rust-port/prd-rust-port/prd-rust-port.md, section Scope and non-goals
