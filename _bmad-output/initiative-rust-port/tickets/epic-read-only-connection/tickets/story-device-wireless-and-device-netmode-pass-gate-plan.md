---
title: 'device-wireless and device-netmode pass gate'
type: feature
ticket: '4'
created: '2026-12-22'
status: done
baseline_revision: '03f07966c60079f5faa138c96f11d4a948e131e4'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick, high-risk-adversarial, high-risk-edge-cases, high-risk-verification-gaps]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-device-wireless-and-device-netmode-pass-gate.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, rust/RULES.md, rust/unit.sh, airos_tui/device/wireless.py, airos_tui/device/netmode.py]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E03-REQ-07, E03-REQ-08, E03-REQ-09, E03-REQ-15, E03-REQ-16, E03-REQ-17, E03-REQ-19, E03-REQ-20, E03-REQ-26, E03-REQ-27, INV-2, INV-3, INV-4, INV-7

**Problem:** The Wireless page's model and the network mode are only in Python, and story 6 builds on them. Gate cannot see the part of both that writes a configuration, four lines in ten, which is the part that can cut an antenna off.

**Approach:** Bridge both modules with seven functions kept out, record them from seeded domains, port and gate them. Live tests compare the seven with the Python, key by key and in order, and prove that they run every line of them.

## Boundaries & Constraints

**Always:** INV-2 — done at the gate. INV-3 — no traffic: no unit opens a socket, file or process (E03-REQ-26). INV-4 — every value of a domain or test is made up, but for the anonymized fixture. INV-7 — no `unsafe`, clippy clean. Both recordings use `--messages` and a scratch `XDG_DATA_HOME`.

**Never:** a change in `airos_tui/` or in another unit; a check of gate loosened, or `// recorded-literal:`; an eighth function out of the recordings; a port over 3,146 (`wireless`) or 1,166 (`netmode`) lines without asking the maintainer (E03-REQ-16, E03-REQ-08); a new known difference without the maintainer's yes; `network_back` (3.6); `advnet.py`, `dhcp.py`, `radio.py` and the screens (E05, E06); a call to these units from `airos-tui`; a push without the maintainer's yes right before it.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Kept by |
|----|----------|--------------|---------------------------|---------|
| E03-REQ-15.5 | the page, read and checked | both webs, access point and station, key and RADIUS, WEP on airOS 6, dual band, fixed country | the Python's state and errors | recording |
| E03-REQ-15.6 | Gen3 boards | `feature.g3=1` on airOS 8 in bridge mode, then without it | `wireless_supported` and `mgmt_vlan_offered`: `false`, then `true` | recording, at every seed |
| E03-REQ-20.3 | `wireless_save` | airOS 8, and each of airOS 6's four pages | the Python's keys, values and order | `tests/wireless.rs` |
| E03-REQ-20.4 | `plan_wireless` | each field of both states, alone, emptied, and several at once; SSIDs with `&amp;`; ACL rules with gaps | the Python's changes, deletions among them | `tests/wireless.rs` |
| E03-REQ-20 | what fails | an unknown page; each field missing from the state | the Python's class and text | `tests/wireless.rs` |
| E03-REQ-20.3 | `netmode_template`, `switch_netmode`, then `restore_network` | both webs, three modes, access point and station, one and two ports, with and without `netmode` | the Python's configuration, in order | `tests/netmode.rs` |
| E03-REQ-20.3 | `plan_mgmt_vlan` | on, off, another ID, the same one; aliases on `br1` and on a VLAN; no management interface | the Python's changes | `tests/netmode.rs` |
| E03-REQ-20.3 | `_renumber` | gaps, out of order, nothing to move | the Python's configuration, in order | `tests/netmode.rs` |
| E03-REQ-20.5 | whole configurations | the simulator's of both webs; the real one of airOS 8 | the same answers from both | both live tests |
| E03-REQ-20.2 | the Python's lines that only the seven reach | the live cases | all run, or the test lists the line with its reason | a test in each unit |
| E03-REQ-09 | a bridge that is its own port | `iface_side` | the Python's `RecursionError`, never a stack overflow | `tests/netmode.rs` |
| E03-REQ-17.5 | recorded configurations | each export that takes a `Config` | no `$object`; an answer other than its default | an offline test in each unit |
| E03-REQ-19.2 | public constants, `_BRIDGE_EBTABLES`, `MAC_RE` | values in order; texts that match and that do not | the Python's | a live test in each unit |
| E03-REQ-27 | no `python3` | each live test binary with an empty `PATH` | no live test passes | a test in each unit |
| E03-REQ-26 | no I/O | `src/port.rs`, `src/port/` | nothing opens anything | review and the `grep` below: no test can show an absence |

</frozen-after-approval>

## Code Map

**[run]**: run on 2026-12-22, in the trial of the refinement (`/var/tmp/airos-tui-e03s4/trial`, a clone of `cc198de`) or here. **[read]**: read. The trial's two `domain.py` are a start, not code to copy: they lack what is listed below.

- **Bridge** **[run]**: `rust-anything bridge . airos_tui/device/X.py --out rust/units/device-X --name airos-tui-device-X --end-state scaffold`, with a `--keep "NAME: gives, copies or changes a Config: live test"` for each of the seven. Then `"messages": true` and `"domain": {"generator": "python3 rust/units/device-X/domain.py"}` in `rust-anything.json`.
- **Lines** **[run: `recorded-from.json`, and the code objects' `co_lines`]**:
  - `wireless`: 945. Only the seven reach 395: `_b`, `_v8_put`, `_v8_ebtables`, `_v8_wireless_save`, `_v6_any_on`, `_v6_put_ack`, `_v6_save_link`, `_v6_put_security`, `_v6_radius_macacl`, `_v6_save_advanced`, `_v6_save_airmax`, `_v6_save_acl`, `wireless_save`, `plan_wireless`. The trial's recording missed nine others, which the new domain has to reach: 536, 680-681 (an airOS 6 repeater with WPA), 1088, 1110 (RADIUS and accounting ports), 1139-1141 (the backup SSID's key), and 87 (`_uesc` of no text), which only a live case with `ssid: None` reaches.
  - `netmode`: 334. Only the seven reach 139: `_drop_iface`, `netmode_template`, `switch_netmode`, `restore_network`, `_mgmt_key`, `_renumber`, `_add_netconf`, `plan_mgmt_vlan`. The trial's recording ran all the rest.
- **What `bridge` leaves out** (E03-REQ-19) **[run: the modules' names less `rust-anything.json`'s]**: the seven; the public constants of each `__all__` (`V6_SAVERS` has no value to compare: story's Notes); and, ported inside:
  - `wireless`: `_uesc`, `_v8_num`, `_v8_antenna_by_id`, `_v8_antenna_id`, `_v8_wireless_state`, `_v6_wmode`, `_v6_wireless_state`, `_v6_wpa_in_cfg`, `_v6_fast_clock`, `_v6_full_mode`, `_ACL_KEY_RE`, `_text_ok`, `_v_eap`, `_v_radius`, and the twelve private ones of the list above.
  - `netmode`: `_ipt_toggle`, `_ipt_on`, `_MGMT_KEYS`, `_ports`, `_hw_ports`, `_drop_iface`, `_mgmt_key`, `_add_netconf`.
- **To reuse** **[read]**: `core-config`'s `Config` (`new`, `from_value`, `copy`, `diff`), `Updates`, `dict`, `int`, `gen3`, `indices`, `next_index`, `find`, `has`, `merge`, `on`, `v8_on`, `cfg_def`, `freqs`, `model_bool`, `js::js_round`, `py::{Pattern, py_str, py_int_of, truthy, py_strip}`; `core-validation`'s `v_ssid`; `device-network`'s `network::{net_mode, net_ifaces, main_iface, dhcp_fallback, plan_dhcp, ip_mode, bridge_of, default_route, name, HW_DEVNAME, Interface}`, `ipv4::{address, network}` and `bridge::{dict, tuple}`; `device-limits`' `board_antennas`, `v6_active_antenna`, `V6_CAPS_KEY`, `fmt_g`; `device-templates`' `mode_sections`, `mode_template`; `airos-tui-testing`. Model of a unit's layout and tests: `device-system`.
- **Whole configurations** **[read]**: the simulator's, as `sim_cfg` of `tests/test_wireless.py:15`, asked of Python by the test; the real one, `tests/fixtures/real/airos8.7.14-nanostation5ac-sta.cfg` with its `.board.info`, read at run time.
- **Gate's `literals`** **[run in the trial]** passes with two recorded values that the module does not write in one line. `wireless` already has two (the SSID's message, the anonymous identity's), so its domain never gives `router`, `soho` nor `600`; `netmode`'s never gives `255.255.255.0` nor `255.255.255.255`.
- **CI** **[read: `tests.yml`]** takes every `rust/units/*`, on Python 3.15.3.

**Helpers of Python (AD-48):**

| Helper | Place | Compared by |
|---|---|---|
| slices by character (`ieee[:-2]`, `full[6:8]`, `sec[:3]`) | 2: `device-wireless`'s `src/port/text.rs` | `wireless.rs` |
| `d[key]`'s `KeyError` | 2: a copy of a few lines in `device-wireless` (story's Notes) | `wireless.rs`; recording |
| `",".join(map(str, …))` | 2: `text.rs`, over `py_str` | `wireless.rs` |
| `re.fullmatch(r"[ -~]*")`, stable `sorted` by a key, `sorted` of texts | 1: bytes, `sort_by_key`, `BTreeSet` | recording; `wireless.rs` |
| `f"{x:g}"` | 4: `device-limits`' `fmt_g` | recording |
| the recursion limit | 2: `device-netmode`, the bridges on the way | `netmode.rs` |
| `int / int`, rounded once | 2: `text.rs`, `quotient` | `wireless.rs` |

## Tasks & Acceptance

**Execution:**
- [x] `rust/units/device-netmode/` -- bridge, domain, recording, port, `tests/netmode.rs` -- the smaller one first: it proves the live tests' shape, whole configurations and the count of lines
- [x] `rust/units/device-wireless/` reads -- bridge, domain, recording, and the port of what crosses (`src/port/` divided by what it does: tables, radio, each web's state, checks) -- E03-REQ-15.5, 15.6
- [x] `rust/units/device-wireless/` writes -- airOS 8's save, airOS 6's four, `plan_wireless`, and `tests/wireless.rs` -- E03-REQ-20
- [x] (orchestrator) the extra check of the story's Notes, in a scratch clone: a fault in each of the seven and in each of the four savers, each behind one environment variable, so that one build serves all; `diff` passes with every fault, and a live test fails with each
- [x] (orchestrator) both gates in the tree, the checks below, and the Data folder compared before and after each recording

**Acceptance Criteria:**
- E03-REQ-15: WHEN the story ends, `rust/audit.jsonl` shall hold a passing gate of each unit on its last code.
- E03-REQ-17.6: Gate's held-out step shall try inputs that the recordings do not have, and pass.
- E03-REQ-20.1: `js_only` of both `rust-anything.json` shall name the seven and no other, each with its reason.
- E03-REQ-26.3: The files, sizes and times of `~/.local/share/airos-tui` shall be the same before and after each recording.

## Implementation Notes

2026-12-22, the implementer's tasks. No gate was run, nor `tests/run.py`, and nothing is committed.

- **`device-netmode`:** 949 lines of port (budget: 1,166), 4,004 recorded cases, `diff` 4004/4004. The recording runs 195 of the 334 lines; the other 139 are the seven's, and `tests/netmode.rs` (8 tests) runs them all.
- **`device-wireless`:** 2,419 lines of port (budget: 3,146), 4,802 recorded cases, `diff` 4802/4802. The recording runs 549 of the 945 lines, the nine that the trial missed among them; the other 396 are the two's 395 and line 87, and `tests/wireless.rs` (9 tests) runs them all. The lists of lines that never ran are empty in both.
- **Other seeds:** four of each domain (101 to 104), 400 calls of each function, asked of the original and of the built module: 70,424 calls and no difference. This is not gate's held-out step, which is still to run.
- **`literals`:** gate's rule, repeated in a script outside the repository, finds none in `netmode` and two in `wireless`, as the trial did: the SSID's message and the anonymous identity's. The keys of a dict do not count, but a text that is one does: `_in_sections`' domain gives keys that no unit writes. A message that the Python writes in two pieces is a `concat!` of the same ones, as in `device-firmware`.
- **Fields that change nothing alone:** `tests/wireless.rs` names them. On airOS 8, `acl_rebuild` (it writes the same rules again) and `flavor`; on airOS 6, `airselect`, `ap`, `flavor` and `autoack_disabled` (`plan_wireless` saves the `link` page for it, and only `advanced` reads it). For the others the simulator's configurations were not enough: six more are made from them, with enterprise profiles, a backup SSID with a key, RADIUS for the MACs, WEP and both bands.
- **`iface_side`'s limit:** 1,100 bridges, one inside another, took the test about 100 s without optimizations. `side_inside`, which takes the bridges on the way, is `pub` so that the test fills them and checks the limit at once, and compares it with `sys.getrecursionlimit()`.
- **`Cargo.lock`:** `cc` and `libc` are held at the versions of the other units.
- **On battery:** the builds, the recordings and the tests ran without the charger, from 85 % to about 70 %.

**Orchestrator, the planted faults (2026-12-22, on battery with the maintainer's yes):** in a scratch clone, all behind one environment variable, so one build of each unit. With none on, `diff` and every test pass. With each of the eleven on, `diff` still passes (4,004 of 4,004; 4,802 of 4,802) and a live test fails:

| Fault in | What it does | Live tests that fail |
|---|---|---|
| `netmode_template` | with one port, goes on as with two | `the_mode_is_changed_and_put_back_as_pythons` |
| `switch_netmode` | skips what airOS 6 alone does with the MTU | the same |
| `restore_network` | a `netmode` that was not there is not taken out again | the same |
| `_renumber` | writes the entries in reverse order | `entries_are_numbered_again_as_pythons`, `the_management_vlan_is_planned_as_pythons` |
| `plan_mgmt_vlan` | leaves the aliases where they were | `the_management_vlan_is_planned_as_pythons` |
| `wireless_save` | keeps RADIUS accounting on an access point with a shared key | `a_change_of_each_field_alone_…`, `several_changes_…` |
| `plan_wireless` | loses the deletions | the same two |
| `link` | no special case for country 2124 | the same two |
| `advanced` | writes `1`, not `2`, for the multicast enhancement | `several_changes_…`, `a_field_or_a_page_that_is_missing_…` |
| `airmax` | lets a station keep polling | the three |
| `acl` | leaves a gap for a rule with a wrong MAC | `a_change_of_each_field_alone_…`, `several_changes_…` |

Two more, as a control, in code that the recordings do reach (`is_ap`; the width `auto` in `radio.rs`): `diff` fails with each.

**Orchestrator, in the tree (2026-12-22, on battery with the maintainer's yes):** both gates passed, 19 of 19 checks each. Held-out: 830 fresh and 450 perturbed inputs (`netmode`), 897 and 420 (`wireless`). `literals` notes 0 and 2. Before them, each unit's fmt, both clippys and tests, the I/O `grep`, and `test_wireless`, `test_netmode` and `test_layers`. The Data folder's names, sizes and times are the same before and after.

Then, with the first code: `cargo test --workspace --locked`, 294 tests; `rust-anything map --check` from the root, 16 of 16 ports; `python3 -u tests/run.py --e2e`, 2,800 OK, 0 FAIL, 0 skipped. The Data folder stayed the same.

**After the review's patches (2026-12-22, on battery with the maintainer's yes):**

- **`device-netmode`:** 992 lines of port, 4,004 cases (recorded again), 11 tests. **`device-wireless`:** 2,447 lines, 4,802 cases (recorded again), 13 tests. Each has a new `tests/spanish.rs`. The lines that the live tests have to run now come from `recorded-from.json`; none is left.
- **Both gated again on the last code:** 19 of 19 checks each. Held-out: 848 fresh and 450 perturbed inputs (`netmode`), 899 and 434 (`wireless`). `literals` notes 0 and 2, as before. Also fmt, both clippys, each unit's tests with `AIROS_WHOLE_PROOF=1`, the I/O `grep`, `cargo test -p airos-tui --locked` (its `catalog.rs` reads the units' texts) and `map --check`, 16 of 16. The Data folder stayed the same.
- **More than the test that was asked for:** `wireless_save` now reads the 33 numbers of both webs' states as numbers, as `docs/design.md` says.
- **Not run again:** `tests/run.py --e2e` and the workspace's other tests, which read nothing that the patches touch; and the eleven planted faults, which the same live tests, with more cases, had caught on the code before the patches.

Pushed to `rust-port` on 2026-12-22, with the maintainer's yes: `dbdf7d5`. CI's run 51220841424 is green in its five jobs, and the release's run 51220841450 builds and proves both targets, with no draft, as there was no tag.

## Plan Change Log

## Review Triage Log

Four lenses, 28 findings: 6 of quick (Q), 14 of adversarial (A), 2 of verification gaps (V) and 6 of edge cases (E); one row for each cause. 0 high; no loopback. All agree that no value that the program gives today is answered otherwise.

| ID | Finding | Verdict | Evidence | Route |
|----|---------|---------|----------|-------|
| Q1, Q2, A1, V2, E5 | A number of the state that is empty, or a field of another kind, is an error of the port's own in some saves: no test empties a number, and `docs/design.md` does not list the difference | medium | run: Python deletes the key on airOS 8 for 17 of its 22 numbers, and writes `None` on airOS 6 for 9 of 11. Of the 33, the port did as Python in 22 and refused 4 that Python writes (airOS 8's `center` and `country`, airOS 6's `chanbw` and `country`); both fail in 5, and 2 change nothing in the simulator's configurations. read: every menu of `screens/wireless*.py` drops a cancelled value before `_wchange`, so no caller sends one. The plan's Design Notes said it, not `design.md` | **Decided by the maintainer (2026-12-22),** asked twice, as the first question said that the port refused all 33 already: it refuses them all, listed in `design.md`. patch: the savers read each as a number, and a test empties each |
| Q3 | The plan's table of helpers lacks `quotient` | low | read: `text.rs`; `the_patterns_the_texts_and_the_quotients_are_pythons` compares it | rejected, as it is the plan's; the table has it now |
| Q4 | `v8_tdd_ratios` and `_v6_page` are recorded with every value that their domain has | low | run: 24 of 24 pairs and 11 of 11 keys in `cases.jsonl`. `RULES.md`, Configurations in recordings; E03-REQ-17.6 | patch: a wider domain |
| Q5, E3, A4 (first half) | `_in_sections` skips what is no text, and refuses a text, a set or a `dict` | low | run: Python answers `True` for `"ab"` and for a `dict`, and raises `TypeError` for `[1, 'a']`. `RULES.md`, Port parameters. Its callers give the constants of `mode_sections` | patch: the Python's answers |
| Q6, A2, E6 | The limit of `iface_side` is not the Python's, and a test's comment says that it is | low | run: Python answers up to 987 bridges, the port up to 1,000 | **Accepted by the maintainer (2026-12-22):** listed in `design.md`. patch: the comments |
| A3 | No test here holds what the port does past 64 bits, which both domains leave out | low | read: both `tests/`; `device-limits` and `device-client` have theirs | patch: an offline test in each |
| A4 (second half), E4 | `v8_widths`' `available` drops a whole float, refuses a tuple, and refuses another kind with no width to look for | low | read: `port.rs`, `widths`. Its caller gives a set or `None` | patch: the Python's answers |
| A5 | A board's or a rule's wrong value is said to be the state's | low | read: `board_text` ends in `unlike` | patch: the words |
| A6 | The count of lines watches a list of functions written by hand | low | read: `recorded-from.json` has the lines that the recording misses, and no test reads them: a new helper of the seven would be watched by nobody | patch: the lines come from there |
| A7 | A line with a condition inside counts as run with one side taken | false | run, in the scratch clone with `sys.monitoring`'s branch events: every side is taken in `netmode.py`; two are not in `wireless.py`, 3.15's own way out of `any()`, and `_v8_put` of `False`, which no save gives it and the port deletes too | rejected |
| A8 | `codes`, `watched`, `Live`, `WHOLE` and two more are written in both tests | low | read: both. `RULES.md`, Tests, has what two crates share in `airos-tui-testing`; a change there gates the ten units that take it again | deferred: with the third user, story 6 |
| A9 | The whole configurations are said to be "in each mode", and none is SOHO's | low | read: `netmode.rs`, `["bridge", "router"]`; SOHO is a relabelled one, or a random one | patch: a real one as a start |
| A10 | The six pages that the port's own `plan_wireless` makes are not checked | low | read: `changed`. The list of fields that change nothing would show some of it | patch: an assertion |
| A11 | airOS 6's whole configurations are only put back over an airOS 8 one | low | read: `netmode.rs`, `&WHOLE[4]`, the simulator's airOS 8 router station | patch: one of the same web |
| A12 | Most recorded answers of `lan_range` and `mgmt_vlan` are empty | low | run: 169 and 166 of 200. `v8_widths` (119) and `v8_station_widths` (104) have enough others | patch: the domain's weights, for the first two |
| A13 | Bridges that repeat a port make `iface_side` exponential | low | read: the Python does the same, and a cache is more state for a configuration that no web writes | rejected |
| A14 | airOS 6's state is one function of 212 lines | low | read: `v6.rs`. No rule is broken and no wrong answer is named | rejected |
| V1 | No test sees these two units' messages in Spanish: a `tr()` that is lost would pass | medium | filed by the lens; run: of the units' tests, only `core-i18n`'s set a language. INV-9 | patch: a live test in each, in Spanish. The units gated before have the same gap: deferred |
| E1 | `mgmt_vlan` reads br0's ports with none in br1, where the Python does not | low | run: with a port numbered past 64 bits Python answers `None`, the port an error | patch: the Python's order |
| E2 | A mask or a width of the board past 64 bits answers otherwise | low | run: `board.netmodes` of 2^64 gives no mode in Python, all in the port | **Accepted by the maintainer (2026-12-22):** listed in `design.md`; A3's tests hold it |

## Design Notes

- **A state is a `serde_json::Map`**, not a struct: 68 fields on airOS 8 and 66 on airOS 6 **[run]**, in the Python's order; a missing one is Python's `KeyError`, and `plan_wireless` lays any change over it. `wireless_save` gives a `Config`, and `plan_wireless` and `plan_mgmt_vlan` give `Updates`. A field of a kind that `wireless_state` never gives is an error of our own that names it, as `Interface::from_value` does.
- **Read lazily, in the Python's order:** with two fields missing, the error is that of the first one read.
- **`iface_side` calls itself** for each port **[run: a `br0` whose port is `br0` gives `RecursionError: maximum recursion depth exceeded`]**. In Rust it would end the process with the screen on. The port carries the bridges on the way and gives that error. The live test compares its class; the domain leaves it out.
- **`None` in a key:** `plan_mgmt_vlan` writes `netconf.None.role` when `br0` has no `netconf`; `network::name` writes it so.
- **The count of lines stays as a test:** the live script turns on `sys.monitoring` (3.12 on; `left_out` before) for the functions listed above, and `_uesc`, and says at the end which lines never ran. The test compares them with a list, empty at first.
- **The planted faults do not stay in the repository:** each is another port, and a test would have to build it. The notes will hold each fault and the test that failed.

## Verification

**Commands** (long ones with the charger, or with the maintainer's yes):
- recordings: `XDG_DATA_HOME=$(mktemp -d) sh rust/unit.sh device-X record`
- `sh rust/unit.sh device-netmode build diff gate`, then `device-wireless` -- `Gate passed.`
- each unit: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` with and without `--features python-module`, `cargo test --locked` -- pass
- `git status --short airos_tui rust/units` -- only the two new folders
- `grep -rnE 'TcpStream|UdpSocket|ToSocketAddrs|std::fs|File::|Command' rust/units/device-{wireless,netmode}/src/port*` -- nothing
- in `rust/`: `cargo test --workspace --locked`; `rust-anything map --check` -- pass
- `python3 tests/test_wireless.py`, `tests/test_netmode.py`, `tests/test_layers.py` -- pass, unchanged
- `python3 -u tests/run.py --e2e` -- 0 FAIL
- after the push: `gh run list --commit $(git rev-parse HEAD)` -- green

**Who runs what:** the implementer does every task but the orchestrator's, in the working tree, with no gate, no battery and no commit. IF something does not behave as this plan says, THEN it stops there and reports it.
