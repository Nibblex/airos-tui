---
title: 'device-discovery passes gate with its I/O as a parameter'
type: feature
ticket: '4'
created: '2026-12-18'
status: done
baseline_revision: 'ef83a35721768d9ee80c82efd1c6e546642fd73e'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/tickets/story-device-discovery-passes-gate-with-its-i-o-as-a-parameter.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, rust/RULES.md, airos_tui/device/discovery.py, AGENTS.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E02-REQ-10, E02-REQ-12, E02-REQ-13, E02-REQ-14, E02-REQ-15, E02-REQ-16, E02-REQ-18, E02-REQ-19, INV-2, INV-3, INV-7

**Problem:** Everything that discovery decides without a socket is only in Python: reading answers and announcements, what to ask and where, merging what was found, the list and its JSON. Stories 7 and 8 open the sockets and need it in Rust.

**Approach:** Bridge `device/discovery.py` with its I/O kept in Python, record its 24 exports from a seeded domain (apart), and port them. Port with their I/O as a parameter, and compare with live tests, what does not cross: the resolver, the interfaces, the ARP text and the networks (C15). Gate it after `device-client`, which gains `SplitResult::hostname`: first in a scratch clone, then in the tree.

## Boundaries & Constraints

**Always:** INV-2 — done at the gate, in the order `device-client` (it changes), `device-discovery`. INV-3 — no traffic: the live tests replace `getaddrinfo` on both sides, and the unit opens nothing. INV-7 — no `unsafe`, clippy clean. Every MAC, name and address of the domain and the tests is made up. What any Python function answers stays, and so do the other units' recorded cases.

**Never:** a check of gate loosened, or `// recorded-literal:`; the port over 2,762 lines without asking the maintainer; a socket, file or process in the unit; `core-config` or `device-network` changed (stop and report if one must: five gates more); a network type of the unit's own (E02-REQ-19.1); the sockets, threads, pace, `_identify`, `_probe_port` and `_probe_host` (2.7, 2.8); the port's state `tls` (2.8); the discovery screen (E03); a push, or anything sent to rust-anything's authors, without the maintainer's yes right before it.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Kept by |
|----|----------|--------------|---------------------------|---------|
| E02-REQ-13 | merging | two devices with one MAC, two MACs at one address, one device found by several protocols | merged as the Python, the protocols in its order | gate (the recording) |
| E02-REQ-13.1 | bad packets | a v1 answer cut inside a field; LLDP with no TTL; CDP with a length of 3; an empty frame | what was read before the cut, or none; no panic | gate (the recording) |
| E02-REQ-13 | the recording | `cases.jsonl` | MACs as `{"$set": …}`, packets whole, cut and oversized, no `$object` | `tests/discovery.rs` (offline) |
| E02-REQ-15, 19 | the seam | the resolver replaced on both sides: a name that resolves, one that does not (`gaierror`), one too long (`UnicodeError`), a `ValueError`; `10.0.0.0/8`; an interface with a /16; an ARP table with an incomplete entry, a MAC of zeros, bad flags, CRLF and non-ASCII bytes; airOS 6's cookie with and without a MAC, and `cookiechecker` | `target_problem`, `scan_ranges`, `read_arp` and `_airos6_mac`: the Python's answers and texts | `tests/discovery.rs` |
| E02-REQ-15.1 | networks | a range inside, equal to and outside a local network; beyond 1,024 addresses; a /31 and a /32; this computer's own addresses | `target_range`, `_local_for`, `query_plan`, `_in_range`, `scan_addresses`: the Python's plan, addresses and errors | `tests/discovery.rs` |
| E02-REQ-16 | no `python3` | the live test binary again with an empty `PATH` | none of its live tests passes | a test in the binary |
| E02-REQ-18, 19.1 | no I/O, no network type | `src/port.rs` and `src/port/` | nothing opens a socket, file or process; no struct for a network | review, and a `grep` in Verification |

</frozen-after-approval>

## Code Map

Tried on 2026-12-18 in a scratch clone of `ef83a35`: `/var/tmp/airos-tui-story2-4/trial/` (a help, not code to copy blindly). **[run]**: run there; **[read]**: read.

- **Bridge** **[run]**: `rust-anything bridge . airos_tui/device/discovery.py --out rust/units/device-discovery --name airos-tui-device-discovery --end-state scaffold` with a `--keep "NAME: reason"` for each of `local_ipv4`, `discover`, `neighbor_sockets`, `listen_neighbors` (sockets), `read_arp` (a file), `target_problem`, `scan_ranges` (`getaddrinfo`), `_airos6_mac` (a header object), `target_range`, `_local_for`, `query_plan`, `_in_range`, `scan_addresses` (an `IPv4Network`, which the bridge would otherwise export). Then `"messages": true` and the domain in `rust-anything.json`.
- **What `bridge` leaves out** (E02-REQ-14) **[run]**:
  - with a message: `active_scan` (a callable), and the 13 kept;
  - with none, because `__all__` lacks them: `_Pacer`, `_get`, `_identify`, `_probe_port`, `_probe_host` (airos-tui-io, 2.8), and `_mac`, `_neighbor`, `_text`, `_finish_neighbor`, `_cdp_addresses`, `_announced`, `_fw_label`, `_suggest_ip`, `_colon_mac`, `_too_big_to_scan` (helpers the exports or the kept ones reach).
  - The 24 exports: `norm_mac`, `_ip_key`, `airos_version`, `parse_discovery`, `_local_iface_for`, `probe_plan`, `discovery_host`, `parse_lldp`, `parse_cdp`, `parse_neighbor_frame`, `merge_neighbors`, `protocols_label`, `_setup_warning`, `discovery_line`, `setup_legend`, `format_discovered`, `discovery_json`, `discovery_table`, `is_airos`, `airos_only`, `parse_ports`, `_https_port`, `_active_entry`, `merge_active`.
- **Domain** **[run]**: the clone's `domain.py`. It makes the devices with the original's own parsers from made-up packets, and gives locally administered MACs and no 255.255.255.0 (2.3's `literals`).
  - 5,600 cases; 51 threw, `parse_ports`' `ValueError`s.
  - Every line of the exports ran (430 of 786; the rest is the kept). Each function gives at least two answers, `setup_legend` its four, and 179 merges joined something.
- **Recorded apart** **[run]**: `XDG_DATA_HOME=<scratch> rust-anything record rust/units/device-discovery --messages --sandbox`. The scratch folder stayed empty, and the Data folder kept its files, sizes and times. With `--sandbox` no coverage is kept: a copy of the unit recorded without it measured the coverage above.
- **To reuse** **[read]**:
  - `device-network`'s `Network` (`port/ipv4.rs`): `parse` (`IPv4Network(text, strict=False)`), `new`, `first`, `last`, `size`, `contains`, `prefix`, `Display`, `Eq`; and `network(ip, mask)` (`_network`). `subnet_of` and `hosts()` come from those.
  - `device-client`: `url::urlsplit`, `SplitResult::port`; `client::setup_steps`.
  - `core-config`: `fmt_countdown`, `Pattern` with `captures` and `captures_iter`, `py::*`.
  - `core-i18n`'s `tr`, `n_`, `Arg`; `device-limits/tests/common/mod.rs` (the runner, `without_python`, `Rng`).
- **Missing** **[read]**:
  - `SplitResult` has no `hostname`. CPython 3.15 takes `_hostinfo[0]`: `None` if empty, else the part before `%` lower-cased, and the zone as it is.
  - `Pattern` has no `split`. `parse_ports`' `re.split(r"[\s,]+", …)` is a split at Python's white space and commas, as every empty word is skipped.
- **Python semantics to keep** **[read]**:
  - `read_arp` opens with `encoding="ascii", errors="replace"`: one U+FFFD a byte past 127, and universal newlines. A `ValueError` of `int(cols[2], 16)` empties the whole answer.
  - `f"{ip:<15}"` and `ljust` count chars.
  - `DISCOVERY_WMODES` looks a number up by Python's equality.
  - `_suggest_ip`'s unpacking raises `ValueError: not enough values to unpack (expected 4, got N)`, or `too many values to unpack (expected 4, got N)`.
  - `.sort(key=list(PROTOCOL_NAMES).index)` raises `ValueError: 'x' is not in list`.
- **`size`** **[run: count]**: 917 lines with `__all__`, so gate allows 2,801; the ticket's 2,762 rules.

## Tasks & Acceptance

**Execution:**
- [x] `rust/units/device-client/src/port/url.rs` -- `SplitResult::hostname`, with a live test against `urlsplit().hostname` in `tests/client.rs` -- `discovery_host` and `_https_port` read it
- [x] `rust/units/device-discovery/` -- the bridge and domain above, the recording apart, `src/port.rs` with thin exports, `src/port/` (devices, packets and frames, plans and networks, texts, bridge), `tests/{discovery.rs,common/}` -- E02-REQ-10, 10.1, 13 to 16, 18, 19
- [x] (orchestrator) in the scratch clone, with the tree's units and their `.rust-anything/`: `sh rust/unit.sh UNIT build diff gate` for `device-client`, then `device-discovery`; once both pass, the same in the tree; the local checks below

**Acceptance Criteria:**
- E02-REQ-10: WHEN the story ends, `rust/audit.jsonl` shall hold a passing 6.1.0 gate of `device-client` and then of `device-discovery`, on their last code.
- E02-REQ-12: Gate's `size` shall count at most 2,762 lines for `device-discovery`.
- E02-REQ-14: The exports of `rust-anything.json` and the Code Map's list shall make the whole module.
- E02-REQ-19: `target_problem` and `scan_ranges` shall take the interfaces and a resolver, and the ARP table's reader its bytes, as C15 lists them.

## Implementation Notes

- **Implementer (2026-12-18), in the working tree, on battery throughout (`axp22x-ac/online` 0 at every reading, 66 % to about 60 %).** As the plan asks, no fmt, clippy, `cargo test`, `unit.sh … build diff` or `tests/test_layers.py` ran: **nothing of this story has been compiled yet.** It stopped there. Nothing committed.
- **`bridge`** gave exactly the trial's exports, left-outs and generated files, byte for byte; `rust-anything.json` is the trial's, with `"messages": true` and the domain.
- **`device-client`:** `SplitResult::hostname` (`port/url.rs`, CPython 3.15's `_hostinfo[0]`, its zone not lower-cased), 13 lines: `size` 995 of 3,359. `tests/client.rs` gains `hostnames_are_pythons` (2,016 texts); its `(500..1900)` range of named hosts is an estimate, to check at its first run.
- **`device-discovery`:** 1,395 lines counted as gate counts them, before rustfmt (`port.rs` 97, `bridge.rs` 77, `device.rs` 250, `packets.rs` 289, `plans.rs` 351, `texts.rs` 331); budget 2,762. A device is a `serde_json::Map`; an interface `plans::Interface { index, name, ip, mask }`; the resolver `FnMut(&str) -> Result<Ipv4Addr, String>`; `parse_arp(&[u8]) -> IndexMap<String, (String, String)>`; `airos6_mac(&[S: Borrow<str>], location)`. `Cargo.toml` adds the four units and `indexmap`; `Cargo.lock` starts as `device-client`'s, for cargo to complete it at the first build.
- **Tests (`tests/discovery.rs`):** offline, `the_recording_holds_sets_and_whole_cut_and_oversized_packets` and `bad_packets_give_what_came_before` (the matrix's bad packets, and no panic on any prefix); live, `targets_are_pythons` (`target_problem`, `scan_ranges` and `scan_addresses`, `getaddrinfo` replaced on both sides), `plans_and_networks_are_pythons`, `arp_tables_are_pythons` (the Python reads each table from a temporary file) and `airos6_cookies_are_pythons`; and `no_live_test_here_passes_without_python`. Their count thresholds are estimates.
- **Deviation: the domain.** The trial's gives four values that `device-network`'s port writes and `discovery.py` does not: `eth0`, `br0`, `192.168.1.20` and `192.168.10.1` (`literals` tolerates two). As the ticket's note and the maintainer's decision of 2026-12-18 for `device-limits` ask, it now gives `eth1`, `br1`, `eth1.10`, `192.168.11.x` and `.21`. Seeds 0 to 59 (336,000 cases) all run, and none of their arguments or answers is a string literal of a dependency or of the port that `discovery.py` does not spell, nor a number past 9. So **the recording differs from the trial's**: 5,600 cases, 51 threw (`parse_ports`); every export gives two answers at least, `setup_legend` its four, and 173 merges joined something (179 in the trial).
- **Recorded apart:** `XDG_DATA_HOME=<scratchpad>/xdg-discovery rust-anything record rust/units/device-discovery --messages --sandbox`; the scratch folder stayed empty, and `~/.local/share/airos-tui` kept its 10 entries, sizes and times.
- **A note of the Code Map that Python does not keep:** on 3.15.3 (and 3.14), `.sort(key=list(PROTOCOL_NAMES).index)` raises `ValueError: list.index(x): x not in list`, not `'x' is not in list`. The port gives the Python's.
- **For the maintainer:** a device of another shape than the program gives (a web that is no dict, a MAC, IP or model that is no text, MACs that are no set of texts, an interface that is not four values) is an error of the port's own, as `docs/design.md`'s "A value of another shape" says of the other units; that entry does not name discovery's devices yet, and adding them needs the maintainer's yes. Also, `probe_plan` and `_local_iface_for` read every interface before they decide, where the Python reads them as it goes (and none for the general broadcast): with interfaces of four values they answer the same.
- **Also run:** the `grep` of Verification (nothing), `rust-anything map --check` (exit 0), and the crosses of literals above.
- **Orchestrator (2026-12-18):** the maintainer accepted that a found device of another shape than the program gives is an error of the port's own; `docs/design.md`'s entry of "a value of another shape" names it. The plan's note on the protocols' sort was wrong: CPython 3.15.3 says `ValueError: list.index(x): x not in list` (run), as the port does.
- **Implementer, second pass (2026-12-18), without the charger as the maintainer allowed for this story; one command at a time, each unit with `CARGO_TARGET_DIR` at its own `target/`; no gate, no battery, nothing committed.**

  | Command | `device-client` | `device-discovery` |
  |---|---|---|
  | `cargo fmt` | wrapped two lines of `hostname`; `--check` clean after | reformatted the new files; `--check` clean after |
  | `cargo clippy --locked --all-targets -- -D warnings` | clean | first `--locked` refused the copied `Cargo.lock`; then one `some_filter` in `texts.rs`; clean after |
  | the same with `--features python-module` | clean | clean |
  | `cargo test --locked` | 10 of 10 after one fix (and the 2 of `js`) | 7 of 7 after one fix (and the 2 of `js`), `no_live_test_here_passes_without_python` included |
  | `sh rust/unit.sh UNIT build diff` | built; 2,400 of 2,400 cases match | built; 5,600 of 5,600 cases match, at the first diff |

  - **Fixed:** `Cargo.lock` of `device-discovery` completed with `cargo metadata --offline` (it added `core-validation`, `device-network` and the unit itself; every registry version stays `device-client`'s). `format_discovered`'s `Some(x).filter(|_| …)` became `truthy(v).then(|| …)` (clippy's `some_filter`). Two test thresholds that the first pass had estimated: `hostnames_are_pythons` names 464 hosts (range now 300 to 700); in `arp_tables_are_pythons` 1,591 of 2,002 tables were empty, as a flag that is no number empties the whole table and came on a line in 5 of 17, so those flags now come in one line of 15. Every compared value matched the Python in both runs; the port itself did not change but for that one clippy line.
  - **`size`, as gate counts it:** `device-discovery` 1,454 of 2,762 (`port.rs` 99, `bridge.rs` 81, `device.rs` 254, `packets.rs` 289, `plans.rs` 366, `texts.rs` 365); `device-client` 999 of 3,359.
  - **Also:** `python3 tests/test_layers.py` exit 0, "FAILURES: none"; `rust-anything map --check` exit 0, both units "matching", next step gate; the `grep` of Verification finds nothing; the cross of the final port's literals with the recording finds only `$set` and `$tuple`.
- **Implementer, after the review (2026-12-18):**
  - `texts.rs`'s `wmode` gives CPython's `TypeError: cannot use '<type>' as a dict key (unhashable type: '<type>')` for a list, a dict, a set, or a tuple that holds one, at its four callers; `tests/discovery.rs` gains `wireless_modes_of_every_kind_are_pythons` (13 modes, 6 refused, against the Python).
  - Both fake resolvers of `tests/discovery.rs` follow one plain rule: a NUL is `ValueError`, a label empty or of more than 63 chars `UnicodeError`, a name of `NAMES` or an IPv4 address resolves, anything else is `gaierror`.
  - The domain gives an empty datagram and an empty frame in 3 % of `parse_discovery`'s and `parse_neighbor_frame`'s cases (E02-REQ-13.1), and the offline test checks that the recording has both. Recorded again apart as before (the scratch folder stayed empty; `~/.local/share/airos-tui` kept its 10 entries, sizes and times): 5,600 cases, 64 threw (`parse_ports`), 14 empty datagrams and 13 empty frames, every export with two answers at least, `setup_legend` its four, 178 merges that joined something; the cross of literals still finds only the codec's words.
  - `cargo fmt`, `cargo clippy --locked --all-targets -- -D warnings` clean; `cargo test --locked --test discovery` 8 of 8; `sh rust/unit.sh device-discovery build diff` 5,600 of 5,600. `size`: 1,474 of 2,762 (`texts.rs` 385).
  - Verification's Commands gain `capture.py --check` and `compare_sims.py`, which the orchestrator runs.
- **Orchestrator, in the tree (2026-12-18, on battery with the maintainer's yes):** `sh rust/unit.sh UNIT build diff gate`, 19 of 19 checks each: `device-client` 2,400 cases, 999 lines, held-out 333 fresh and 249 perturbed; `device-discovery` 5,600 cases, 1,474 of 2,762 lines, its five dependencies left out of `size`, `literals` with no recorded value, held-out 1,080 fresh and 550 perturbed. Then both clippys of both units, `map --check`, `test_layers.py`, the `grep` (nothing), `capture.py --check` (103 cases and 24 defaults), the Data folder untouched, `cargo test --workspace --locked` (144 tests in 20 binaries), `compare_sims.py` (13,009 requests to 200 devices, no difference, the digest of always) and `AIROS_SIM=rust python3 -u tests/run.py --e2e` (2419 OK, 0 FAIL, 6 skipped). The battery went from 66 % to 10 %.
- Commit `082b1a6`, pushed with the maintainer's yes (with `ef83a35`). **CI run 50347728422 failed** in `rust` on both architectures, in `wireless_modes_of_every_kind_are_pythons` alone: CI runs the units' live tests with the runner's Python 3.12.3, which says `TypeError: unhashable type: 'list'`, where 3.14 and 3.15 say `cannot use 'list' as a dict key (unhashable type: 'list')` (run: 3.10.22, 3.14.10, 3.15.3). The port keeps 3.15's text. The test now writes the port's text in the older form when the Python's answer has it, and compares the type that does not hash. It passed on 3.15.3 and on 3.10.22, and `device-discovery` was gated again: 19 of 19, 5,600 cases.
- Commit `7cea0b2`, pushed with the maintainer's yes. CI run 50350623182, green in its five jobs: in `rust`, `device-discovery`'s 5,600 of 5,600 cases and its live tests on the runner's Python 3.12.3; `suites-rust-sim` 2350 OK, 0 FAIL, 6 cases skipped.

## Plan Change Log

## Review Triage Log

One lens (quick), 6 findings: 0 high, 0 medium, 5 low, 1 false, 0 maybe-false. The interfaces are an intent gap, which the maintainer settled without reverting the code.

| ID | Finding | Verdict | Evidence | Route |
|----|---------|---------|----------|-------|
| Q2 | An interface that is not four values is an error of the port's own, where the Python may answer before it reads it (`"lo"`, the general broadcast, a match before it) | low | read: `port.rs`, `plans.rs` `interfaces`; every caller gives `local_ipv4`'s, or `getifaddrs`' in 2.7 | intent_gap, settled: accepted; `docs/design.md` |
| Q3 | A `wmode` that is a list, a dict or a set is looked up as none, where the Python raises `TypeError` | low | run: CPython 3.15.3 says `cannot use 'list' as a dict key (unhashable type: 'list')` | patch |
| Q4 | E02-REQ-13.1's empty frame is not in the recording that the matrix names | low | true: no empty `$bytes` among the 400 cases of `parse_neighbor_frame` | patch: the domain, recorded again |
| Q5 | Verification lacks `capture.py --check` and `compare_sims.py`, which AGENTS.md asks after a change in `rust/` | low | true (story 2.3 lacked them too; CI's `rust` job ran them green) | patch |
| Q6 | The two fake resolvers of the test are not the same rule | low | true: `encode("idna")` against a count of chars; the targets of today agree | patch |
| Q1 | No gate of `device-client` on its new code, none of `device-discovery` | false | the story's state: they come after these patches | rejected |

**The gates rehearsed in the scratch clone, before the patches:** `device-discovery` passed every check but `size`, which counted its dependencies: a gate's state copied from the tree does not count in another folder, so none was "gated" there but `core-i18n`. `literals` reads the dependencies either way and passed ("no recorded values written into the port"). It reproduced 5,600 of 5,600 cases, and the held-out step 1,117 fresh and 550 perturbed. `device-client` gave the same: 2,400 cases, `literals` passed, and `size` counted `core-config`.

## Design Notes

- **A device is a `serde_json::Map`**, the Python's dict with its keys in order. Those of `parse_discovery` lack `port`, `protocols` and `web`, and the merges add them at the end, which the recording compares. Its MACs are the bridge's `{"$set": …}`, sorted, and its pairs `{"$tuple": …}`.
- **An interface is `Interface { index, name, ip, mask }`** (C15's four). Networks are `device-network`'s `Network`, so the unit defines none.
- **The resolver** is `FnMut(&str) -> Result<Ipv4Addr, String>`, with its errors in the units' form, `"socket.gaierror: …"`, `"UnicodeError: …"` or `"ValueError: …"`. `target_problem` catches `gaierror` and `UnicodeError` (and its subclasses); `scan_ranges` also catches `ValueError` and `IndexError`, as the Python does. Story 7's resolver gives those classes.
- **The ARP reader takes the file's bytes** (`parse_arp(&[u8])`) and decodes them as the Python's `open` does. `airos-tui-io` then only reads the file, and C15's "the text" is what the unit makes of them.
- **`_airos6_mac`** takes the `Set-Cookie` values and the first `Location`, or `""`.
- **Messages** that the Python writes in pieces are `concat!` of the same pieces.

## Verification

**Commands:**
- in the clone, then in the tree: `sh rust/unit.sh device-client build diff gate`, then `device-discovery` -- `Gate passed.` each time
- `device-client` and `device-discovery`: fmt, `cargo clippy --all-targets` with and without `--features python-module`, `cargo test`; then `rust-anything map --check` -- pass
- in `rust/`: `cargo test --workspace --locked` -- pass
- `python3 rust/crates/airos-tui-sim/tests/golden/capture.py --check` (Python 3.15) -- pass
- `python3 tests/compare_sims.py` (Python 3.15) -- pass
- `grep -rnE 'TcpStream|UdpSocket|ToSocketAddrs|std::fs|File::|Command|getaddrinfo|^pub struct .*Network' rust/units/device-discovery/src/port.rs rust/units/device-discovery/src/port/` -- nothing
- `python3 tests/test_layers.py` -- pass; the Data folder's files, sizes and times before and after the recording -- the same
- `AIROS_SIM=rust python3 -u tests/run.py --e2e` -- 0 FAIL
- after the push: `gh run list --commit $(git rev-parse HEAD)` -- green in its five jobs

**Who runs what:** the implementer does every task but the one marked (orchestrator), in the working tree, and does not commit. It runs no `gate` and no battery. One command at a time, it may run each unit's fmt, clippys and tests and `sh rust/unit.sh UNIT build diff`, but only while `/sys/class/power_supply/axp22x-ac/online` is 1: it reads it before each build or test run, and with 0 it stops and reports. Its report gives the port's lines, counted as gate does; over the budget, it stops. IF something does not behave as this plan says, THEN stop at that point and report it.
