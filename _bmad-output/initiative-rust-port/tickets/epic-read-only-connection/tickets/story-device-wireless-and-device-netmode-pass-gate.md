---
id: 4
type: story
title: "device-wireless and device-netmode pass gate"
parent: epic-read-only-connection
covers: [E03-REQ-07, E03-REQ-08, E03-REQ-09, E03-REQ-15, E03-REQ-16, E03-REQ-17, E03-REQ-19, E03-REQ-20, E03-REQ-26, E03-REQ-27]
invariants: [INV-2, INV-3, INV-4, INV-7]
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, rust/RULES.md, rust/unit.sh, airos_tui/device/wireless.py, airos_tui/device/netmode.py]
after: [3]
refined: true
hitl: false
risk: high
---

# device-wireless and device-netmode pass gate

## Description

The Wireless page's model, the largest of the eleven, and the network mode pass gate. Gate never sees the part of both that writes a configuration, about four lines in ten, so live tests prove it against the Python. Story 6's `device-services` and `device-status` build on these units.

## Requirements

The two units:

- **E03-REQ-15 — Gated units:** Each of `device-wireless` and `device-netmode` shall pass `rust-anything gate` locally, recorded in `rust/audit.jsonl` (INV-2).
- **E03-REQ-15.5 — Every line:** The recordings of both units shall run every line of the exports that cross, but those that the plan explains.
- **E03-REQ-15.6 — Gen3 boards:** The recordings shall hold `wireless_supported` and `mgmt_vlan_offered` on a Gen3 board, where airOS 8 answers no.
- **E03-REQ-16 — Over the budget:** IF a unit's port exceeds its `size` budget, THEN the builder shall stop and ask the maintainer.
- **E03-REQ-26 — No I/O in a unit:** The Rust port of each of the two units shall open no socket, file or process.

What writes a configuration:

- **E03-REQ-20 — Configurations given back:** Each function kept out of the recording because it gives, copies or changes a `Config` shall have a test that compares it with the Python.
- **E03-REQ-20.1 — The seven:** The builder shall keep out of the recordings only `wireless_save`, `plan_wireless`, `netmode_template`, `switch_netmode`, `restore_network`, `_renumber` and `plan_mgmt_vlan`.
- **E03-REQ-20.2 — Every line of them:** The live tests shall run every Python line that only those seven reach, but those that the plan explains.
- **E03-REQ-20.3 — Keys in order:** Each live test of those seven shall compare every key, its value and the order of the keys.
- **E03-REQ-20.4 — Every field:** The live test of `plan_wireless` shall change each field of both webs' state, alone and with others.
- **E03-REQ-20.5 — Whole configurations:** The live tests of those seven shall use whole configurations of both webs, besides random ones.

The recordings:

- **E03-REQ-17 — Configurations recorded:** The recordings of both units shall hold their configurations from a `domain`, never from `--from-tests`.
- **E03-REQ-17.5 — Right answers:** Those recordings shall hold, for each export that takes a `Config`, an answer that only a key of that configuration gives.
- **E03-REQ-17.6 — Something left to try:** The `domain` of each unit shall leave out some values of its parameters, for gate's held-out step.
- **E03-REQ-17.7 — Made up:** The recordings shall hold only made-up names, MAC addresses, Wi-Fi keys, passwords and configurations (INV-4).
- **E03-REQ-17.8 — Texts compared:** The builder shall record both units with `--messages` (AD-5).
- **E03-REQ-26.3 — A scratch Data folder:** The builder shall record both units with `XDG_DATA_HOME` in a scratch folder (AD-8).

What else gate does not see:

- **E03-REQ-19 — What the bridge drops:** The plan shall list every name of the two modules that `bridge` left out.
- **E03-REQ-19.2 — Constants compared:** A live test shall compare each public constant of both modules, and `_BRIDGE_EBTABLES`, with the port's.
- **E03-REQ-27 — No Python, no pass:** IF `python3` is missing, THEN each test that compares with the Python shall fail.

The helpers of Python (AD-48):

- **E03-REQ-07 — Where a helper goes:** The builder shall put each helper of Python in the first place of AD-48's order that serves.
- **E03-REQ-08 — No place left:** IF none of AD-48's four places serves, THEN the builder shall stop and ask the maintainer to sign a `[[size]]` decision.
- **E03-REQ-09 — Helpers compared:** Each helper of Python that this story ports shall have a test in its unit that compares it with CPython.

## Invariants & Boundaries

- Binding invariants: `INV-2` (done at the gate), `INV-3` (no traffic to real devices), `INV-4` (no secrets in files), `INV-7` (what the compiler checks).
- Must not change: `wireless.py`, `netmode.py` and the rest of the Python program; the port and the recording of each unit already gated.
- Out: `network_back` (story 6); `advnet.py`, `dhcp.py` and `radio.py` (E05); the Wireless and Network screens (E05, E06); a call to these units from `airos-tui`.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E03-REQ-15 | `rust/audit.jsonl` | Both gates passed, on the last code | Review |
| E03-REQ-15.5 | The lines that `record` says it ran | All those of the exports that cross, or the rest explained one by one in the plan | Review |
| E03-REQ-15.5 | Both webs as access point and as station; WPA by key and by RADIUS; WEP on airOS 6; a dual-band board; a fixed country | The Python's state and errors | Gate |
| E03-REQ-15.6 | `feature.g3=1` on airOS 8, in bridge mode; then the same inputs without it | `false` from both; then `true` from both | Gate |
| E03-REQ-16 | The `size` lines | At most 3 times the module's lines plus 50 | Gate |
| E03-REQ-20.1 | `js_only` in both `rust-anything.json` | The seven and no other, each with its reason | Review |
| E03-REQ-20, E03-REQ-20.3 | `wireless_save` on airOS 8 and on each of airOS 6's four pages | The Python's configuration, key by key and in its order | Live test |
| E03-REQ-20, E03-REQ-20.3 | `netmode_template` and `switch_netmode`: both webs, the three modes, access point and station, one port and two | The Python's configuration, in its order | Live test |
| E03-REQ-20, E03-REQ-20.3 | `restore_network` after each of those switches, with and without a `netmode` in the original | The Python's configuration, in its order | Live test |
| E03-REQ-20, E03-REQ-20.3 | `plan_mgmt_vlan`: turned on, turned off, changed to another ID, and the same ID again; IP aliases on `br1` and on a VLAN's interface; no management interface | The Python's changes, deletions among them | Live test |
| E03-REQ-20, E03-REQ-20.3 | `_renumber` on entries with gaps, out of order, and with none to move | The Python's configuration, in its order | Live test |
| E03-REQ-20 | A page that does not exist, or a state without a field | The Python's error: its class and text | Live test |
| E03-REQ-20.2 | The Python lines that the live tests run, measured once | All those that only the seven reach, or the rest explained one by one in the plan | Review |
| E03-REQ-20.4 | Each field that `wireless_state` gives, on each web, also emptied; then several at random; an SSID and a backup SSID with `&amp;`; MAC ACL rules numbered with gaps | The Python's changes, deletions among them | Live test |
| E03-REQ-20.5 | The simulator's configurations of both webs, and the real one of airOS 8 | The same answers from both | Live test |
| E03-REQ-17, E03-REQ-17.5 | The recorded cases of each export that takes a `Config` | No `$object`; each has an answer other than its default | `cargo test` |
| E03-REQ-17.6 | gate's held-out step | It tries inputs that the recording does not have, and passes | Gate |
| E03-REQ-17.7 | Both `domain` scripts, and the values that the live tests write | Every value is made up; the real configuration of E03-REQ-20.5 is the anonymized fixture | Review |
| E03-REQ-17.8 | `rust-anything.json` or the recording of each unit | It compares the texts of the errors | Review |
| E03-REQ-26.3 | The real Data folder before and after recording | Untouched | CLI |
| E03-REQ-19 | The modules' names beside each `rust-anything.json` | Exports plus the plan's list make each whole module | Review |
| E03-REQ-19.2 | The constants, `V8_RATES`, `V6_SECURITY` and `NO_ACK_DISTANCE` among them; `MAC_RE` on texts that match and that do not | Equal to the Python's, in its order where it has one; the pattern matches the same texts | Live test |
| E03-REQ-26 | `src/port.rs` and `src/port/` of both units | Nothing opens a socket, a file or a process | Review |
| E03-REQ-27 | The live tests with no `python3` in `PATH` | They fail | `cargo test` |
| E03-REQ-07 to E03-REQ-09 | The plan's list of new helpers | Each has its place in AD-48's order and its test against CPython | Review |
| Must not change | `git diff` of the story's commit | Nothing in `airos_tui/`, nor in the folder of another unit | CLI |

Verify: `sh rust/unit.sh <unit> build diff gate` passes on both units; the seven functions that write a configuration match the Python in live tests; and CI is green.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/epic-read-only-connection.md, sections Requirements (E03-REQ-07 to E03-REQ-09, E03-REQ-15 to E03-REQ-17, E03-REQ-19, E03-REQ-20, E03-REQ-26, E03-REQ-27), Notes
- architecture — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, sections Codebase grounding (The eleven units), AD-48
- contract — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, section unit_seam (C15)
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections AD-5, AD-8, AD-9
- architecture — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, sections AD-36, AD-37
- port rules — rust/RULES.md, Helpers of Python, Configurations in recordings, What gate does not see

## Notes

- Decision: 2026-12-22 (the maintainer) — Extra check for this high-risk story: a fault planted in each of the seven functions, and in each of airOS 6's four savers, passes `diff` and fails a live test. It shows that the live tests see what gate does not.
- Decision: 2026-12-22 (the maintainer) — `V6_SAVERS`, a table of functions, is the one public constant with no value to compare: `wireless_save` on each page compares what it does.
- Decision: 2026-12-22 (the maintainer) — Three known differences are accepted, and are in `docs/design.md`: an empty number of the Wireless page's state, or a value of it of another kind, is an error of the port's own, where Python deletes the key or writes `None`; `iface_side` follows up to 1,000 bridges one inside another, some more than Python; and a mask or a width of `board.info` past 64 bits is read as the nearest number. No screen and no web gives any of the three.
- Decision: 2026-12-22 (the maintainer) — `core-config` does not change in this story, as in story 3: every unit would be gated again. A helper of a few lines that another unit already has, as the `KeyError` of a missing key, gets its own copy in the unit that needs it.
- Tried on a throwaway copy, with a first domain: `bridge` leaves out none of the seven by itself, as it does not know the imported `Config`, so each needs a `--keep`. The recordings ran 541 of the 945 lines of `wireless.py` and 195 of the 334 of `netmode.py`; almost all the rest is what the seven write.
- `netmode_template` takes no configuration and gives a `Config`. Given a plain `dict`, the other six fail with an `AttributeError` as soon as they write. They answer only with nothing to write, as `plan_mgmt_vlan` does with no management interface: a recording would hold nothing else.
- A set crosses the bridge as `{"$set": [20, 40]}`, a tuple as `{"$tuple": […]}`.
- Gate's `literals` takes two recorded values that the module does not write in one line, and fails with three. It reads the dependencies' code too. `device-wireless` fills both with messages: `core-validation`'s SSID one, and the anonymous identity's, which Python writes in two pieces. So its domain gives no value that only a dependency writes, as the trial's `router` and `600`. The trial's domain of `device-netmode` gave two, `255.255.255.0` and `255.255.255.255`: other masks avoid them.
- Every function that both ports need from `core-config`, `core-validation`, `device-network`, `device-limits` and `device-templates` is already public there.
- The real configuration of E03-REQ-20.5: tests/fixtures/real/airos8.7.14-nanostation5ac-sta.cfg, read at run time, as no unit includes a file from outside its crate.
