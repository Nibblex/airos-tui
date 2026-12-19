---
id: 8
type: story
title: "The active search finds the antennas that stay silent"
parent: epic-binary-and-discovery
covers: [E02-REQ-20, E02-REQ-30, E02-REQ-37, E02-REQ-38, E02-REQ-39, E02-REQ-40, E02-REQ-42, E02-REQ-49]
invariants: [INV-1, INV-3, INV-4, INV-7, INV-8, INV-9]
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, airos_tui/device/discovery.py, airos_tui/cli.py, tests/test_neighbors_netns.py]
after: [7]
refined: true
hitl: false
risk: medium
---

# The active search finds the antennas that stay silent

## Description

With `--active-scan`, `airos-tui` asks each address for its web and lists the airOS antennas that have discovery, CDP and LLDP off, at the Python's pace and with its requests. It also names the addresses whose TLS is too old for this version, which the Python could open.

## Requirements

- **E02-REQ-37 — Active search:** WHEN run with `--active-scan`, `airos-tui` shall list the airOS antennas whose web answers, told apart as AD-41 says.
- **E02-REQ-37.1 — No credentials:** The active search shall send no user, password or cookie.
- **E02-REQ-37.2 — Asked again:** IF an address gives no answer or has no route, THEN the active search shall ask it once more at the end.
- **E02-REQ-37.3 — What it asks:** The active search shall ask the addresses that the Python asks, never the computer's own.
- **E02-REQ-37.4 — Too many addresses:** IF the target has more than 1,024 addresses, THEN `airos-tui` shall show the Python's text and exit with status 2.
- **E02-REQ-37.5 — Together:** `airos-tui` shall show each antenna once, with every protocol that found it.
- **E02-REQ-37.6 — A network left out:** IF no target is given and a network of the computer has more than 1,024 addresses, THEN `airos-tui` shall say that it is left out.
- **E02-REQ-20 — Same requests:** The active search shall send the Python's headers, and in `Host` every port but 80.
- **E02-REQ-38 — Spaced connections:** The active search shall open at most 40 new connections a second.
- **E02-REQ-38.1 — At the same time:** The active search shall ask at most 64 addresses at once.
- **E02-REQ-39 — Old TLS noted:** IF addresses answer with a TLS that rustls does not support, THEN `airos-tui` shall name them in one note after its list.
- **E02-REQ-39.1 — Not twice:** That note shall leave out the addresses that the list already shows.
- **E02-REQ-40 — Ctrl+C:** WHEN the first Ctrl+C arrives, `airos-tui` shall show within 0.5 s what the active search has found.
- **E02-REQ-42 — Command line:** `airos-tui` shall take C14's `--active-scan`, with or without `--discover`, and `--ports`.
- **E02-REQ-42.2 — A bad port:** IF a port of `--ports` is not from 1 to 65535, THEN `airos-tui` shall say so and exit with status 2.
- **E02-REQ-30 — Debug log:** WHILE `--debug` is on, `debug.log` shall hold each request of the active search, with its answer or its error.
- **E02-REQ-49 — Namespace suite complete:** WHERE it runs the Rust program, `tests/test_neighbors_netns.py` shall run its ARP case too.

## Invariants & Boundaries

- Binding invariants: `INV-1` (same behavior toward the antenna), `INV-3` (tests only on 127.0.0.0/8 and in namespaces), `INV-4` (no secrets in files), `INV-7` (no `unsafe`, clippy), `INV-8` (only the addresses that the user asks for), `INV-9` (two languages).
- Must not change: what story 7 lists without `--active-scan`; the Python program.
- Never: the word antenna for an address of the old-TLS note, since nobody can tell.
- Never: a unit's name that C15 does not list, used without adding it to C15 and `__all__` and gating that unit and its dependents again.
- Out: the discovery screen (E03); the journals of both programs compared (story 9).

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E02-REQ-37, E02-REQ-42 | In a namespace, the simulator as airOS 8 and as airOS 6 at 127.0.0.20:8080; both programs with `--active-scan --target 127.0.0.20 --ports 8080` | The same standard output, status 0 | `tests/compare_programs.py`, CI |
| E02-REQ-37 | In a namespace: a closed port; no route; another web; an HTTP that only sends to its HTTPS, which answers, is refused and is too old; a service that is no web; HTTPS behind `tests/tls_front.py` | The outcomes of AD-41's chart | `cargo test` |
| E02-REQ-20, E02-REQ-37.1 | What the simulator's journal holds after a search over HTTP and one over HTTPS | No `Cookie` nor form; `Host` with every port but 80 | `cargo test` |
| E02-REQ-37.2 | A listener that never answers | Asked in the first round and once more | `cargo test` |
| E02-REQ-37.3, E02-REQ-37.4 | A /29 that holds the computer's own address, in a namespace; `--target 10.0.0.0/8` | Five addresses asked, not its own; the Python's text and status 2 | Namespace suite, `cargo test` |
| E02-REQ-37.6 | No target and `--listen 0`, in a namespace whose interface has a /16 | The Python's note, with a part of that network as its example | Namespace suite |
| E02-REQ-37.5 | One antenna at an address of 127.0.0.180 to 127.0.0.199, where discovery and its web both answer | One line, found by both | `cargo test` |
| E02-REQ-38 | 200 addresses with a test's own `Clock` | 25 ms or more of that clock between two connections | `cargo test` |
| E02-REQ-38.1 | 200 addresses in a namespace, each connection held open by the test until 64 are | 64 are reached, and never 65 | `cargo test` |
| E02-REQ-39, E02-REQ-39.1 | Two addresses with TLS 1.0 only, one of them found by Ubiquiti discovery | The note names the other one, in both languages | `cargo test` |
| E02-REQ-40 | One SIGINT during a search of addresses that never answer | The list so far, long before the search's end | `tests/compare_programs.py`; the 0.5 s, by hand |
| E02-REQ-42.2 | `--ports 0`, `--ports 443,x` | The Python's text, and status 2 | `cargo test` |
| E02-REQ-30 | `--active-scan --debug` | One entry for each request, with its answer or its error | `tests/compare_programs.py` |
| E02-REQ-49 | The namespace suite with `AIROS_TUI_BIN` | The antenna at 10.77.0.5 with the MAC that ARP gave, on its interface | Namespace suite |

Verify: `airos-tui --active-scan --target 127.0.0.20 --ports 8080` lists the simulator's antenna as the Python does, and an address with TLS 1.0 only is named in the note after the list.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery.md, sections Requirements (E02-REQ-20, E02-REQ-30, E02-REQ-37 to E02-REQ-40, E02-REQ-42, E02-REQ-49), Notes
- architecture — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, sections Component and state flows, AD-38, AD-39, AD-40, AD-41
- contract — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, sections http_transport (C8), clock_and_stop (C11), command_line (C14), discovery_seam (C15)
- project rules — AGENTS.md, section Policy

## Notes

- The pace is for the routers on the way: with bursts, the Python once found 2 to 6 of 9 antennas behind one; spaced at 40 a second, all 9 (`ACTIVE_RATE`'s comment in `device/discovery.py`).
- The ARP case keeps the Python simulator, at 10.77.0.5, which the Rust one refuses (AD-40).
- Story 7 adds `tests/compare_programs.py`, which gains the cases of this story.
- A known difference with the Python: it opens a web with TLS 1.0, and this version names its address instead (AD-39).
- From 2.4: _Pacer, _get, _identify, _probe_port and _probe_host stayed in the Python, for airos-tui-io; device-discovery gives _https_port, airos6_mac (the Set-Cookie values and the first Location, or ''), _active_entry, merge_active, scan_addresses and hosts() of a Network.
- From 2.6: the active search asks through airos_tui_io::http::request(Request), taken by value: stream gives it the connection already open and closes it, host_default_port is 80 also over TLS, body_limit 65536 gives a cut body as it came (but a cut chunked one is BadAnswer). It returns Failure {error: Transport, reason, source}: the search words it as _get does (the class and its text) and writes each exchange to the debug log itself, since http does neither. UnsupportedTls is the state tls. A port of that TLS that also answers in the clear is no web over HTTP (AD-39).
- From 2.7: the active search is one more entry of discover::run's searches (a name and a closure), and puts what it finds in an airos_tui_io::discovery::Found, whose by_address() gives it to merge_active; local_ipv4() and resolve() are there too. A worker left behind after Ctrl+C is wait_for's (0.3 s). With it come: the hint that names --active-scan (ACTIVE_HINT, said when nobody answered without the active search), and so NO_HINT leaves tests/compare_programs.py; --active-scan and --ports in cli.rs, its help and its tests, where --active-scan is now an unknown option; and the ARP case of tests/test_neighbors_netns.py, which the Rust program skips until then.
