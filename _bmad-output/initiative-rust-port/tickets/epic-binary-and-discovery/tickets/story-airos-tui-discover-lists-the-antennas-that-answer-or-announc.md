---
id: 7
type: story
title: "airos-tui --discover lists the antennas that answer or announce themselves"
parent: epic-binary-and-discovery
covers: [E02-REQ-30, E02-REQ-31, E02-REQ-33, E02-REQ-34, E02-REQ-35, E02-REQ-36, E02-REQ-40, E02-REQ-41, E02-REQ-42, E02-REQ-43, E02-REQ-44, E02-REQ-45, E02-REQ-46, E02-REQ-47, E02-REQ-48, E02-REQ-49]
okrs: [OKR-1]
invariants: [INV-1, INV-3, INV-4, INV-6, INV-7, INV-8, INV-9]
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, airos_tui/cli.py, airos_tui/device/discovery.py, airos_tui/screens/discovery.py, tests/test_neighbors_netns.py, docs/design.md, .github/workflows/tests.yml, AGENTS.md]
after: [4, 6]
refined: true
hitl: false
risk: high
---

# airos-tui --discover lists the antennas that answer or announce themselves

## Description

The Rust `airos-tui` runs for the first time. It lists the antennas that answer Ubiquiti discovery or announce themselves by CDP and LLDP, as the Python does, in English and Spanish. Story 8 adds `--active-scan` and `--ports` to its command line.

## Requirements

- **E02-REQ-33 — Ubiquiti discovery:** WHEN run with `--discover`, `airos-tui` shall list the airOS antennas that answer Ubiquiti discovery, as the Python does.
- **E02-REQ-33.1 — Every network:** WHEN no target is given, `airos-tui` shall ask through each interface, from its first IPv4 address outside 127.0.0.0/8.
- **E02-REQ-33.2 — A range elsewhere:** WHEN the target is a range of no local network, `airos-tui` shall ask address by address, as the Python does.
- **E02-REQ-33.3 — A bad target:** IF the target is not valid, THEN `airos-tui` shall show the Python's text and exit with status 2.
- **E02-REQ-34 — CDP and LLDP:** WHILE it listens with raw sockets, `airos-tui` shall add to its list the airOS antennas that announce themselves by CDP or LLDP.
- **E02-REQ-34.1 — Its own frames:** `airos-tui` shall leave out the frames that the computer itself sends.
- **E02-REQ-35 — No promiscuous mode:** `airos-tui` shall hear CDP and LLDP by joining their four multicast groups on every interface but `lo`.
- **E02-REQ-36 — No privilege:** IF the raw sockets cannot be opened, THEN `airos-tui` shall say so and go on with the other searches.
- **E02-REQ-40 — Ctrl+C:** WHEN the first Ctrl+C arrives, `airos-tui` shall show within 0.5 s what it has found.
- **E02-REQ-41 — Second Ctrl+C:** WHEN a second Ctrl+C arrives, `airos-tui` shall exit with status 130.
- **E02-REQ-42 — Command line:** `airos-tui` shall take C14's options but `--active-scan` and `--ports`, with their values and defaults.
- **E02-REQ-42.1 — A bad option:** IF an option or its value is not valid, THEN `airos-tui` shall name it and exit with status 2.
- **E02-REQ-43 — Outputs:** `airos-tui` shall write the list or the JSON to standard output, and everything else to standard error.
- **E02-REQ-43.1 — Same list:** `airos-tui` shall write the table, and the JSON's fields and order, as the Python does.
- **E02-REQ-43.2 — Compared in CI:** CI's `rust` job shall run `tests/compare_programs.py`, which compares what both programs print for the same search.
- **E02-REQ-44 — Exit codes:** `airos-tui` shall end with the exit codes of C14.
- **E02-REQ-45 — Two languages:** `airos-tui` shall show its help, errors and results in the language that the user chose (INV-9).
- **E02-REQ-46 (OKR-1) — Version first:** `airos-tui --version` shall print its version before it reads a file or installs the catalog.
- **E02-REQ-47 — Only searches:** IF run with no option that searches, THEN `airos-tui` shall show C14's text and exit with status 2.
- **E02-REQ-30 — Debug log:** WHEN run with `--debug`, `airos-tui` shall say at its end where `debug.log` is.
- **E02-REQ-30.3 — No debug log:** IF `debug.log` cannot be opened, THEN `airos-tui` shall say why and exit with status 1.
- **E02-REQ-31 — Panic:** IF the main thread or a worker panics, THEN `airos-tui` shall write `last-error.txt` and exit with status 1.
- **E02-REQ-48 — Known limit:** `docs/design.md` shall say that the static binary resolves names only with `/etc/hosts` and DNS.
- **E02-REQ-49 — Namespace suite in CI:** CI's `rust` job shall run `tests/test_neighbors_netns.py` with the Rust program on both architectures.
- **E02-REQ-49.1 — The groups seen:** WHERE it runs the Rust program, that suite shall check the four groups in `/proc/net/dev_mcast`.
- **E02-REQ-49.2 — An old program:** IF the Rust program is older than a source it was built from, THEN the checks that run it shall fail.

## Invariants & Boundaries

- Binding invariants: `INV-1` (the Python's datagrams), `INV-3` (tests only on 127.0.0.0/8 and in namespaces), `INV-4` (private files), `INV-6` (nothing else to install), `INV-7` (no `unsafe` written by us), `INV-8` (only the user's networks), `INV-9` (two languages).
- Must not change: the Python program; `tests/test_neighbors_netns.py` without `AIROS_TUI_BIN`; `airos-tui-simulator`.
- Never: promiscuous mode; a search on the host's real networks from a test.
- Never: a unit's name that C15 does not list, used without adding it to C15 and `__all__` and gating that unit and its dependents again.
- Out: `--active-scan` and `--ports`, the ARP case of the namespace suite (story 8); the journals (story 9); the screens (E03).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E02-REQ-33, E02-REQ-43, E02-REQ-43.1, E02-REQ-43.2 | In a namespace: `airos-tui-simulator --port 8080 --mgmt-ip 127.0.0.20 --discovery 10001`; then both programs with `--discover --target 127.0.0.1`, as a table and with `--json` | The same standard output but for the uptime; status 0 | `tests/compare_programs.py`, CI |
| E02-REQ-33.1 | No target and `--listen 0`, in a namespace with two veth pairs, one end with two IPv4 addresses | The query leaves through both, each time from that end's first address | Namespace suite |
| E02-REQ-33.2 | In a namespace, `--discover --target 127.0.0.0/29`, with a listener of the test on each of its six addresses and one that answers | Each one that does not answer is asked twice, and the other one is not asked again | `tests/compare_programs.py` |
| E02-REQ-33.3 | `--discover --target 10.0.0.0/8` | The Python's text and status 2 | `tests/compare_programs.py` |
| E02-REQ-34, E02-REQ-34.1, E02-REQ-35, E02-REQ-49.1 | The namespace suite with `AIROS_TUI_BIN` | The same checks as the Python, no device twice, the four groups on each interface but `lo`, no interface promiscuous | Namespace suite |
| E02-REQ-36 | `--discover --target 127.0.0.1 --listen 3` without `CAP_NET_RAW` | The Python's message, the list, and status 0 | `tests/compare_programs.py` |
| E02-REQ-40, E02-REQ-44 | `--discover --target 127.0.0.1 --timeout 600`, one SIGINT once the antenna has answered | It ends long before its time, with the list and status 0 | `tests/compare_programs.py`; the 0.5 s, by hand |
| E02-REQ-41 | A process of the tests with the same handler that waits: one SIGINT, and the second once it says that it saw the first | Status 130 | `cargo test` |
| E02-REQ-42, E02-REQ-42.1 | `DEVICE` alone and with `--target`; each option as `--name value` and `--name=value`; `--timeout x`; `--disc`; `--lang fr` | `--target` wins; the same search; the option named, and status 2 | `cargo test` |
| E02-REQ-44, E02-REQ-45 | `--discover --target 127.0.0.9 --timeout 1` with `--lang es`, with `AIROS_LANG=es` and with `LANG=es_AR.UTF-8` | "No respondió ninguna antena airOS en 127.0.0.9." and status 1 | `tests/compare_programs.py` |
| E02-REQ-45 | `--help` with `--lang en` and `--lang es` | Every option of this story, in that language, and status 0 | `cargo test` |
| E02-REQ-46 | `--version` with an unreadable Data folder and `AIROS_LANG=es` | `airos-tui <version>` and status 0; the code prints it first | `cargo test`, review |
| E02-REQ-47 | No arguments; only `--json` | C14's text in both languages, and status 2 | `cargo test` |
| E02-REQ-30, E02-REQ-30.3 | `--discover --target 127.0.0.1 --debug`, with `XDG_DATA_HOME` at a folder, and at a regular file | Its path at the end; the reason and status 1 | `tests/compare_programs.py` |
| E02-REQ-31 | A panic planted in a worker, in a test build | `last-error.txt` with mode 0600, and status 1 | `cargo test` |
| E02-REQ-48 | `docs/design.md` | The limit, with `antenna.local` as its example | Review |
| E02-REQ-49 | A push | The suite green with the Rust program on both architectures | CI |
| E02-REQ-49.2 | A source newer than `rust/target/debug/airos-tui` | The namespace suite and `tests/compare_programs.py` fail before they search | CLI |

Verify: `airos-tui --discover --target 127.0.0.1` prints the same table as the Python for the simulator's antenna, and `tests/test_neighbors_netns.py` passes with the Rust program, locally and in CI.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery.md, sections Requirements (E02-REQ-30, E02-REQ-31, E02-REQ-33 to E02-REQ-36, E02-REQ-40 to E02-REQ-49), Notes
- architecture — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, sections Component and state flows, AD-40, AD-41, AD-43, AD-44
- contract — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, sections clock_and_stop (C11), command_line (C14), discovery_seam (C15)
- contract — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml, section simulator_cli (C1)
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections AD-10, AD-16, AD-18
- project rules — AGENTS.md, sections Policy, Running and verifying

## Notes

- Extra check for this high-risk story: a build that joins three groups and not four passes every other check of the namespace suite and fails REQ-49.1's. A veth filters nothing, so only `/proc/net/dev_mcast` shows it.
- No test waits for the 0.5 s of REQ-40: the team's rule allows no limit under 5 s. The test gives it 600 s to end and sees it end; the builder measures the 0.5 s by hand.
- `--discover` with no target searches the networks of the computer that runs it: never outside a namespace without the maintainer's yes (INV-3).
- Where a case waits for an answer, it gives `--timeout 10`, and the range cases `--timeout 15`: the second question to an address leaves at 0.4 times the timeout, and the team's rule asks for 5 s at least.
- The change that adds the suite and `tests/compare_programs.py` to CI's `rust` job names both in AGENTS.md (finding F32 of E01's retrospective).
- `tests/compare_programs.py` stays out of the battery, as `tests/compare_sims.py` does: CI's `suites` job builds no Rust. It runs in a namespace because discovery always asks port 10001, which the e2e scenarios use.
- The `airos-tui` package names its version in `rust/airos-tui/Cargo.toml`: 0.0.0 until story 10.
- From 2.4: device-discovery's target_problem and scan_ranges take the interfaces (Interface: index, name, ip, mask) and a resolver FnMut(&str) -> Result<Ipv4Addr, String> whose errors carry Python's class: 'socket.gaierror: …' or 'UnicodeError: …' (a label empty or past 63 chars) are caught as the Python catches them, and another class goes up; the I/O's resolver must give those classes. parse_arp takes the bytes of /proc/net/arp. Devices are serde_json Maps with the Python's keys in order (MACs as $set, pairs as $tuple).
- From 2.5: clock::Stop's set() takes a lock, so a signal handler cannot call it and signal-hook's flag::register does not take it: a thread on signal-hook's safe iterator::Signals calls set() at the first Ctrl+C and ends the program with 130 at the second. debug::start(&DataDir) gives the path or the io::Error that --debug tells; panic::install(DataDir) writes last-error.txt and nothing on the screen.
- From 2.6: CI runs the live tests on Python 3.12.3, and the local 3.12 is 3.12.16, with fixes that it lacks: try them against v3.12.3's library (a copy of the local 3.12 with that tag's modules) before the push. airos-tui-io's tests/common has outside() for a test that runs again in a namespace.
