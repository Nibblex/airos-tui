---
title: 'airos-tui-simulator answers discovery and sends CDP and LLDP'
type: feature
ticket: '10'
created: '2026-12-15'
status: done
baseline_revision: 'be0478a1d732dc7aa0574de898a1aac009065b18'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, airos_simulator/server.py, airos_simulator/frames.py, airos_simulator/cli.py, airos_simulator/device.py, tests/test_neighbors_netns.py, rust/RULES.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E01-REQ-28, E01-REQ-34, E01-REQ-35, E01-REQ-36, E01-REQ-37, INV-3, INV-7, INV-9

**Problem:** The Rust simulator accepts `--discovery`, `--announce` and `--announce-every` and does nothing with them, so the e2e scenarios discovery, english, services and netmode cannot run against it, and no one can listen to its CDP or LLDP.

**Approach:** Add to `rust/crates/airos-tui-sim` the discovery responder (any address it is given, one C2 `udp` line per datagram) and the announcements of `sim-frames`' frames through a `pnet_datalink` channel (AD-30), each on its own thread under the device's lock, as `server.py:124-165` does; `make_server` and the CLI start them.

## Boundaries & Constraints

**Always:** INV-3 — tests run `--announce` only inside `unshare -rn`, where they first check that there are only `lo` and their own veth pair; the uConsole's interfaces, `wlan0` and the default route are never touched. INV-7 — no `unsafe` in the project's code; `cargo clippy --workspace --all-targets -- -D warnings` passes. INV-9 — the `--announce` error in both languages. The channel is opened with `promiscuous: false`, and never for an interface that does not exist. Stories 1.6 to 1.9's HTTP paths and journal keep their behavior. Debug builds; battery checked before long runs; temporaries under `/var/tmp/airos-tui-story10/`, deleted at the end.

**Never:** receive CDP or LLDP (E02); `--seed` (story 1.11); the control API, its `serve_discovery` call and `test_neighbors_netns.py`'s switch to `SIM_CMD` (1.12); change any unit, the Python simulator or the e2e scenarios' steps; push without the maintainer's yes right before it; any traffic to an antenna or the maintainer's network.

**Decided at planning:** the responder takes any address within 127.0.0.0/8 and refuses the rest, as the HTTP listeners do (E01-REQ-30.9); every `serve_discovery` in the tests uses 127.0.0.1. `pnet_datalink 0.35.0` (AD-30) is not in the offline cache: the maintainer approved fetching it, with its dependencies, from crates.io (2026-12-15). CI's `rust` job gains the step `suites` already has, which allows unprivileged user namespaces, so the announcement test runs there.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E01-REQ-34, 37 | v1 query | `01 00 00 00` with `--journal` | the Python's reply; one `udp` line, `answered: true`, `data` in hex | — |
| E01-REQ-34.1, 37.1 | another datagram | `02 00`, an empty one, one over 2,048 bytes | no reply to the first two; `answered: false`; the third cut at 2,048 | — |
| E01-REQ-34.4 | discovery off | `discovery.status=disabled`; the key missing | no reply, `answered: false`; answered | — |
| E01-REQ-34 | while it restarts | a v1 query during `--restart` | answered, as the Python's, which never looks at the restart here | — |
| E01-REQ-34.2 | any address | the responder started on 127.0.0.170, another port | it answers there | outside 127.0.0.0/8, or a port taken: an error, nothing opened |
| E01-REQ-35, 35.2, 35.4 | what is sent | in a namespace: airOS 8; with CDP on; with LLDP off; airOS 6 with CDP on | LLDP; CDP and LLDP; none; CDP only: the Python's bytes | — |
| E01-REQ-35.1 | period | `--announce-every 0.2` | the first at once, then one round per period | a negative or NaN period: one round, then none, as the Python's `sleep` raises |
| E01-REQ-35.3 | restarting | a change applied | no frame until it answers again | — |
| E01-REQ-36 | no privilege | `--announce lo`, `--lang en` and `es`, as a user | exit 2, argparse's usage and `--announce needs root or CAP_NET_RAW ([Errno 1] Operation not permitted)` | a missing interface, with privilege: the same message with `[Errno 19] No such device` |

</frozen-after-approval>

## Code Map

- **Python reference:** `server.py:124-140` (`serve_discovery`), `:143-165` (`AnnounceError`, `serve_announcements`), `:212-219` (`make_server`: discovery first, only if the port is truthy; then the announcements, closing the server on failure); `cli.py:117-118` (`ap.error`); `device.py:788-804` (`discovery_reply`), `:806-819` (`announcements`).
- **The Rust crate (`rust/crates/airos-tui-sim/src/`):** `server.rs` — `Make` (no discovery or announce fields yet), `make_server`, `MakeError`, `listen` (the 127.0.0.0/8 check and `inet_aton`), `timer` and `sleep` (Python's `time.sleep` errors) as models for the two threads; `journal.rs` — `Journal::http` with `seq` under its mutex: add the `udp` entry beside it; `cli.rs:194-213` parses the three flags, `:8` says they wait for this story; `device.rs` has `reachable_ips`, `down_until`, `boot`.
- **Units:** `sim-frames` — `cdp_frame`, `lldp_frame`, `port::frames::{LLDP_TRUE, ip_bytes}`; `sim-data` — `tables::{MAC, FIRMWARE, MODEL}`. The Spanish of the `--announce` error is already in both catalogs.
- **`pnet_datalink` 0.35.0 (its `linux.rs`, read for this plan):** `Config::default()` is promiscuous; `channel()` opens the socket, then binds it by `interface.index`, so index 0 would bind it to every interface; `send_to(frame, None)` sends the bytes as they are; a failed `socket()` gives `EPERM`.
- **Tests:** `tests/common/mod.rs`; `tests/golden/capture.py` and `cli.json`; `tests/test_neighbors_netns.py:15-30` shows the namespace and the veth pair. `.github/workflows/tests.yml`: the `suites` job's step "Allow unprivileged user namespaces"; the `rust` job lacks it.
- **e2e:** the four scenarios left are discovery, english, services (`--discovery 10001`) and netmode; `keys` and `small` start no simulator.

## Tasks & Acceptance

**Execution:**
- [x] `rust/crates/airos-tui-sim/Cargo.toml`, `rust/Cargo.lock` -- `pnet_datalink = "0.35.0"`, locked -- AD-30
- [x] `src/device.rs` -- `discovery_reply`, `announcements` -- E01-REQ-34, 35.2, 35.4
- [x] `src/discovery.rs`, `src/announce.rs`, `src/journal.rs` -- the responder (a public function taking the shared device, an address and a port), the announcements' thread, the `udp` entry -- E01-REQ-34 to 34.4, 35 to 35.4, 37, 37.1
- [x] `src/server.rs`, `src/cli.rs` -- `make_server` starts them in the Python's order; the `--announce` failure is argparse's error, exit 2 -- E01-REQ-28, 36
- [x] `tests/discovery.rs` -- the matrix's datagram rows on 127.0.0.160–199 and free ports; `discovery_reply` compared with the Python's by `python3 -I` over bridge, router, station, airOS 8 and 6 (the uptime aside) -- E01-REQ-34, 37
- [x] `tests/announce.rs` -- runs itself again inside `unshare -rn` with a veth pair; a `python3 -I` listener on the other end gives the frames, compared with the Python's `announcements()`; the period, the restart, a missing interface; without privilege outside it (left out, and said, when the test itself has `CAP_NET_RAW`). No assertion may depend on how fast the machine is, beyond a minimum wait -- E01-REQ-35, 36
- [x] `.github/workflows/tests.yml` -- the user-namespace step in the `rust` job -- E01-REQ-35.5
- [x] local checks below; git, the full battery and CI are the orchestrator's

**Acceptance Criteria:**
- E01-REQ-34.3: WHEN `AIROS_SIM=rust python3 -u tests/run.py --e2e` runs, every e2e scenario shall pass.
- E01-REQ-35: WHEN the Python `airos-tui --discover --target 127.0.0.1 --listen 3 --json` runs inside a namespace against `airos-tui-simulator --mgmt-ip 127.0.0.61 --discovery 10001 --announce v1 --announce-every 0.5`, it shall list one device found by `ubnt` and `lldp`, and by `cdp` too once `discovery.cdp.status=enabled` is applied through its web.
- INV-7: `grep -rn "unsafe" rust/crates/airos-tui-sim/src` shall find only the `forbid`.

## Implementation Notes

Implemented 2026-12-15 by a subagent, on top of `be0478a`. What deviates from the plan, or decides what it left open:

- **The acceptance command needs `--target 127.0.0.1`.** Without a target, `airos-tui --discover` asks by broadcast, which never reaches 127.0.0.1: it finds the simulator by `lldp` only, the Python's as much as the Rust's (both run in a namespace). `tests/announce.rs` gives the target, as `test_neighbors_netns.py` does, and then finds it by `ubnt` and `lldp`, and by `cdp` too once it is applied through the web.
- **A send that fails with `ENETDOWN` is made again, once.** After its interface has been down, `pnet_datalink`'s socket keeps that error and fails the first send once it is up; the Python's socket, bound to no protocol, does not. Seen in a namespace: without the second send, a whole round of LLDP was lost each time the interface came up.
- **No new message.** The catalog is `core-i18n`'s, and no unit changes here: a reply that fails is written as `The request from {peer} failed: {error}`, and a round that fails, or a period that Python's `sleep` refuses, as `The timer failed: {error}`.
- **Errors.** `MakeError` gains `Discovery` (the `Cannot listen at` line with 127.0.0.1 and the discovery port) and `Announce`. A reply too long for UDP is also written to standard error and journaled unanswered.
- **Known difference.** CPython cuts an interface's name at 15 bytes before it looks for it, so `--announce` with a longer name whose first 15 bytes are an interface announces there. Rust answers `[Errno 19] No such device`.
- **Tests.** Each test that announces runs itself again, alone, in a namespace of its own; it stops unless its `/proc/self/ns/net` differs from the one outside and its only interface is `lo`, and it fails if no test ran inside. `common::wait_lines` now waits up to 30 s instead of 2; `outcome` moved from `live.rs` to `common`.

**Verification (2026-12-15):**

- In `rust/`: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`: pass (25 unit tests, 9 announce, 7 discovery, the CLI's goldens, 11 live, 14 maintenance, 7 server, 7 web6, 7 catalog). `tests/announce.rs` and `tests/discovery.rs` also pass against Python 3.10.22, 3.12.16 and 3.14.10 (3.15.3 is the default), and three runs in a row with the four cores busy.
- Seventeen mutations of `announce.rs`, `discovery.rs`, `server.rs`, `device.rs` and `cli.rs` (the restart, the second send, the first round, the period, promiscuous mode, the privilege of a missing interface, the two bytes of a query, a missing `discovery.status`, the 2,048 bytes…): each one fails `tests/announce.rs` or `tests/discovery.rs`.
- `AIROS_SIM=rust python3 tests/e2e/e2e.py discovery english services netmode`: `FAILURES: none`, in 2 min 13 s.
- `airos-tui-simulator --announce lo --lang es` as a user: exit 2, `--announce necesita root o CAP_NET_RAW ([Errno 1] Operation not permitted)`; in English too, and for a missing interface.
- `grep -rn "unsafe" rust/crates/airos-tui-sim/src`: only the `forbid`.
- Not run here, the orchestrator's: the two full batteries, git and CI.

- Orchestrator (after the review's patches): workspace fmt, clippy and `cargo test --locked` pass (announce 9, discovery 8, web6 7, live 11, maintenance 14, server 7, unit 25, CLI goldens, catalog), nothing left out; `--announce lo --lang es` as a user exits 2 with the message. `AIROS_SIM=rust python3 -u tests/run.py --e2e`: 2257 OK, 0 FAIL in 393 s, e2e 87 OK in 27 groups, every scenario on the Rust simulator (the in-process suites still take the Python one, until story 1.12). `python3 -u tests/run.py --e2e`: 2257 OK, 0 FAIL in 395 s, emu suites ran. Both were run again one after the other: the first time the orchestrator started them together, they share ports and folders, and `test_emu6_pages` failed for it (a 404 from the other run). CI waits for the push.
- Commit `fbc7ab9`, pushed to `rust-port` with the maintainer's yes (with `be0478a`). CI run 49472083944: `rust` green on `ubuntu-24.04` and `ubuntu-24.04-arm`, `tests/announce.rs` whole in the runners' namespaces (9 of 9, nothing left out), every unit's `diff` whole; `suites` green on Python 3.10 and 3.x.

## Plan Change Log

- 2026-12-15 (review Q5): E01-REQ-35's criterion named `airos-tui --discover` with no target, which cannot find the simulator by `ubnt`: the responder is on 127.0.0.1, as the Python's, and a broadcast never reaches it. Amended with `--target 127.0.0.1`, as `tests/test_neighbors_netns.py` searches. Known-bad state avoided: a criterion that no simulator meets. KEEP: the code as built.

## Review Triage Log

Quick review (one context-free reviewer), 6 findings: 0 high, 2 medium, 4 low, 0 false, 0 maybe-false; 5 patched, 1 amended in the plan.

| ID | Finding | Verdict | Evidence | Route |
|----|---------|---------|----------|-------|
| Q1 | `tests/announce.rs`: the loop for a busy machine ends at the first empty search | medium | `--discover` exits 1 with `[]` when it finds nothing, which `output()` makes an error | patch: searches again |
| Q2 | The privilege guard covers the Rust test, not the `python3` it starts with `--announce lo` (INV-3) | medium | a `python3` with `cap_net_raw` would announce on the host's `lo`, with no time limit; this machine's has none (`getcap`) | patch: the interpreter's capability checked, and a limit |
| Q3 | "The responder comes before the announcements" asserts only exit code 1, on the default port | low | a taken 8080 gives the same code | patch: a port of its own and the whole line |
| Q4 | `--announce` refuses an interface's alternative name, which the Python takes | low | run in a namespace: the Python binds `longaltname0` as `v1`, Rust says `No such device` | doc: a known difference; resolving it needs `unsafe` or another crate |
| Q5 | The plan's E01-REQ-35 criterion is false as written | low | no broadcast reaches 127.0.0.1 | Plan Change Log |
| Q6 | No test reaches a reply that `send_to` refuses | low | the oversized case fails earlier, in `discovery_reply` | patch: a case between 65,507 and 65,535 bytes |

## Design Notes

- **Responder.** `recvfrom(2048)`; the first two bytes decide; under the device's lock, `running["discovery.status"]` missing or `enabled` answers, built before the lock is released and sent after. No tick and no restart check. `seq` is taken after the datagram is handled (C2's `order`); `t` is when it arrived. A datagram's `-v` writes nothing.
- **Reply.** `01 00`, the body's length, then the TLVs in the Python's order: `02` per address (`reachable_ips() or ["0.0.0.0"]`, MAC then `ip_bytes`), `01`, `0A` (uptime + 3 days, 4 bytes), `0B`, `0C` (`LBE-5AC-Gen2` or `NSM5`), `0D`, `0E` (3 for an access point, else 2), `14`, `03`.
- **Announcements.** Each round: under the lock, nothing if `now < down_until`, else `announcements()`; a failed send is ignored; then Python's `sleep(every)`. CDP needs `discovery.cdp.status == "enabled"`; LLDP airOS 8 and `discovery.lldp.status` missing or, lowercased, in `LLDP_TRUE`.
- **One deviation.** Where a configuration makes the reply or a frame raise (an address such as `999.1.1.1`), the Python's thread dies and never answers again, even once the configuration is right. In Rust the thread writes the failure to stderr (`tr`, as the timer's), journals `answered: false`, and goes on.
- **Opening the channel.** Find the interface by name; if it is not there, open a channel on `lo` first, only to learn whether the privilege is missing (the Python opens its socket before it binds it), and report `[Errno 19] No such device` if it is not. OS errors are written as Python writes them: `[Errno N] text`.
- **Order in `make_server`.** The first listener, the responder, the announcements; a responder that cannot bind is the Python's uncaught `OSError`: the "Cannot listen at" line and exit 1, as story 1.6 set.

## Verification

**Commands:**
- in `rust/`: `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo test --workspace --locked` -- pass
- `cargo build -p airos-tui --locked`; `AIROS_SIM=rust python3 tests/e2e/e2e.py discovery english services netmode` -- no failure
- `airos-tui-simulator --announce lo --lang es` as a user, outside any namespace -- exit 2, `--announce necesita root o CAP_NET_RAW ([Errno 1] Operation not permitted)`
- `AIROS_SIM=rust python3 -u tests/run.py --e2e`, then `python3 -u tests/run.py --e2e`, tree untouched while they run -- 0 FAIL each
- CI after the push -- `rust` and `suites` green on both architectures, `tests/announce.rs` run and not left out
