---
id: 13
type: story
title: "The Python 2.1.3 searches every network of this computer"
parent: epic-binary-and-discovery
covers: [E02-REQ-82, E02-REQ-83, E02-REQ-84, E02-REQ-85]
invariants: [INV-3, INV-8, INV-9]
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery-retrospective.md, _bmad-output/initiative-rust-port/research/network-situations.py, airos_tui/device/discovery.py, airos_tui/screens/discovery.py, airos_tui/cli.py, docs/design.md, AGENTS.md]
after: []
refined: true
hitl: true
risk: medium
---

# The Python 2.1.3 searches every network of this computer

## Description

Whoever gives the computer a second address to reach an antenna with factory settings finds it, and a computer with no address, or one slow web, no longer spoils a search. It is the Python program's fix, on `main`, and the maintainer takes part: they approve the push and the release.

## Requirements

- **E02-REQ-82 — Every network:** The Python `airos-tui` shall search every IPv4 network of each of this computer's interfaces, except those of 127.0.0.0/8.
- **E02-REQ-82.1 — Own address:** Ubiquiti discovery shall send each general query once through each network of each interface, from this computer's first address there.
- **E02-REQ-82.2 — Active search:** The active search shall ask once each address of those networks, except all of this computer's own.
- **E02-REQ-82.3 — One network:** WHEN the target is one of those networks, Ubiquiti discovery shall send its queries only from this computer's addresses there.
- **E02-REQ-82.4 — Interface named:** The list shall name the interface of an antenna's network, also when that address has a label.
- **E02-REQ-82.5 — Same limits:** The active search shall leave out the networks that 2.1.2 leaves out: over a /22, with its note, and a /31 or /32.
- **E02-REQ-83 — No IPv4:** IF this computer has no IPv4 address outside 127.0.0.0/8, THEN `--discover` shall say so on standard error.
- **E02-REQ-83.1 — No wrong causes:** IF this computer has no such address, THEN no search shall name an antenna setting, another network or a firewall as the cause.
- **E02-REQ-83.2 — On the screen:** IF this computer has no such address, THEN the discovery screen and its active search shall show that message.
- **E02-REQ-83.3 — Still listening:** IF this computer has no such address, THEN `--discover` shall still listen for CDP and LLDP.
- **E02-REQ-83.4 — Loopback:** WHEN the target is in 127.0.0.0/8, or a name that resolves there, `--discover` shall search it without that message.
- **E02-REQ-83.5 — Addresses unknown:** IF the program cannot read this computer's addresses, THEN it shall search as 2.1.2 does, without that message.
- **E02-REQ-83.6 — No count of none:** IF this computer has no such address, THEN `--discover` shall not say that it asks 0 addresses.
- **E02-REQ-83.7 — Bad target:** IF the target is not valid, THEN `--discover` shall say only that, and exit with 2.
- **E02-REQ-84 — One slow web:** IF a request of the active search is not answered whole 15 s after its connection opened, THEN the search shall give that request up.
- **E02-REQ-84.1 — As one with no answer:** WHEN the active search gives a request up, it shall treat that address as one that did not answer in time.
- **E02-REQ-85 — Release:** WHEN the maintainer approves it, the Python 2.1.3 shall be on PyPI and be GitHub's latest release.
- **E02-REQ-85.1 — Documented:** `main`'s `docs/design.md` shall say what the search does in the three situations.

## Invariants & Boundaries

- Binding invariants: `INV-3` (only namespaces and 127.0.0.0/8), `INV-8` (nothing leaves the user's networks unasked), `INV-9` (both languages).
- Must not change: the query, the headers and the pace of the searches; the exit codes; what 2.1.2 does with one address for each interface; Python 3.10; the standard library only.
- Out: the Rust program and `rust-port` (story 14); IPv6; how long the Python takes to end after Ctrl+C.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E02-REQ-82, E02-REQ-82.2 | In a namespace, `10.0.0.5/30` and `192.168.1.2/29` on one interface; `--active-scan` | 6 addresses asked: one of the first network and five of the second | Suite |
| E02-REQ-82, E02-REQ-82.1 | The same, seen from the other end of the link | One query from each address in each round | Suite |
| E02-REQ-82.1, E02-REQ-82.2 | Two addresses of one network on one interface | One query in each round; neither address is asked for its web | Suite |
| E02-REQ-82.1 | Two interfaces on one network | One query through each, as in 2.1.2 | Suite |
| E02-REQ-82.5 | A second network of a /16, and one of a /32 | The note on the first; neither is asked | Suite |
| E02-REQ-82.3 | `--target 192.168.1.0/29`, then its broadcast | Queries from 192.168.1.2 only | Suite |
| E02-REQ-82.4 | The second address with the label `v0:x` | The antenna's interface is `v0` | Suite |
| E02-REQ-83, E02-REQ-83.1, E02-REQ-83.3 | A link up with no address: the table and `--json`, in English and Spanish, with a CDP announcement | The message, and the antenna that announced itself | Suite |
| E02-REQ-83, E02-REQ-83.1, E02-REQ-83.6 | The same with nobody announcing, and `--active-scan` | The message, none of the three causes, no "0 addresses", exit 1 | Suite |
| E02-REQ-83.7 | The same, with `--target 10.0.0.0/8` and with a text that is no address | 2.1.2's error alone, exit 2 | Suite |
| E02-REQ-83.2 | The discovery screen and its active search with no address | The message, none of the three causes | Suite |
| E02-REQ-83.4 | No address but 127.0.0.1; `--target 127.0.0.1`, and `localhost` | The simulator's antenna, with no message | Suite |
| E02-REQ-83.5 | A system whose interfaces cannot be read | 2.1.2's search, with no message | Suite |
| E02-REQ-84, E02-REQ-84.1 | A web that sends one byte every 2 s beside an antenna | The antenna is listed, the search ends by itself after its second round, and `debug.log` has `TimeoutError: timed out` | Suite |
| E02-REQ-84 | A web that answers whole after 7 s | Found, as in 2.1.2 | Suite |
| E02-REQ-85, E02-REQ-85.1 | `pip download airos-tui==2.1.3`; GitHub's latest; `docs/design.md` | There; `v2.1.3`; the three situations | CLI, review |

Verify: in a namespace with two networks on one interface, `airos-tui --discover --active-scan` lists an antenna of the second one; PyPI has 2.1.3.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery.md, sections Requirements (E02-REQ-82 to E02-REQ-85), Notes
- retrospective — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery-retrospective.md, section Behavior (F18 to F20)
- the three situations, as the retrospective made them — _bmad-output/initiative-rust-port/research/network-situations.py
- project rules — `rust-port`'s AGENTS.md (`main` has none), sections Policy, Where things are

## Notes

- Decision: 2026-12-19 — The maintainer approved the texts: "This computer has no IPv4 address, so it cannot search a network: connect it to one and give it an address (by DHCP or by hand)." and «Este PC no tiene ninguna dirección IPv4, así que no puede buscar en ninguna red: conéctalo a una y dale una dirección (por DHCP o a mano).»
- Decision: 2026-12-19 — 15 s for one request (the maintainer). Today each read may take 8 s, and that stays. An antenna with a slow TLS needs a few seconds, so 15 s leaves it room.
- The kernel gives every address of an interface, and the netmask of each, to the standard library's `ioctl` (run in a namespace on 2026-12-19, with a label too). No third-party package is needed.
- The work goes on a branch from `main`. Its tests have none of `rust-port`'s helpers, and its version is `__version__` in `airos_tui/__init__.py`, which `publish.yml` compares with the tag.
- Every address of this computer stays in the list of interfaces, and repeated networks go only when sending: with one address for each network, the search asks this computer's other one (run on 2026-12-19).
