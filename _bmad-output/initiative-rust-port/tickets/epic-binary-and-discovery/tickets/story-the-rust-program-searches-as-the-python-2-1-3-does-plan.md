---
title: 'The Rust program searches as the Python 2.1.3 does'
type: feature
ticket: '14'
created: '2026-12-20'
status: done
baseline_revision: '9f02f33afa522bcea8b58a2ac5aaa96e811bf009'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/tickets/story-the-rust-program-searches-as-the-python-2-1-3-does.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, rust/RULES.md, docs/design.md, AGENTS.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E02-REQ-82, E02-REQ-83, E02-REQ-84, E02-REQ-84.2, E02-REQ-86, E02-REQ-86.1, E02-REQ-86.2, E02-REQ-87, E02-REQ-87.1; INV-1, INV-2, INV-3, INV-7, INV-8, INV-9

**Problem:** `rust-port` still has the Python 2.1.2, and the Rust `airos-tui` has its faults: it searches one network of each interface, blames the antenna when this computer has no IPv4 address, and never ends beside a web that never ends its answer.

**Approach:** Bring 2.1.3's two commits to `rust-port`, make the Rust do the same, record and gate again the three units that they touch, and have the suite of the situations and the comparison check both programs from then on. One push has it all.

## Boundaries & Constraints

**Always:**
- INV-1: what each program sends and says with one address for each interface stays. INV-2: a unit is done at its gate. INV-3: tests only in namespaces and on 127.0.0.0/8. INV-7: no `unsafe`, no `unwrap` outside tests. INV-8: nothing leaves the user's networks unasked. INV-9: the text is 2.1.3's, in both languages.
- Decision: the two points that 2.1.3's notes tell under Security (characters in names, control characters in `debug.log`) are ported too.
- Decision: no new difference with the Python. So one IP with two netmasks on an interface gives its first netmask, as 2.1.3; and the whole TLS handshake has the time of one read (8 s in the search, the client's own in `AirOS`), as Python's has. Today the Rust gives that time to each byte that comes, which `docs/design.md` does not list.
- The push waits for the maintainer's yes, and takes `540f95d` and `9f02f33` too.

**Never:** a change in the behavior of the Python 2.1.3; a new 0.x; the screens' side of E02-REQ-83.2 (E03); a limit to the lists or any other private point; a change in `airos-tui-testing`, which would make six gates stale.

## I/O & Edge-Case Matrix

`netns`: `tests/test_networks_netns.py`, with each program. `programs`: `tests/compare_programs.py`. `cargo`: `cargo test`, of the crate or unit named.

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling | Kept by |
|----|----------|--------------|---------------------------|----------------|---------|
| E02-REQ-82, 87.1 | Two networks on one interface; two addresses of one; two interfaces on one; a label; one too big | Story 13's cases | The same checks pass: whom it asks, from where, what it lists | None | netns |
| E02-REQ-82 | Overlapping networks on one interface | `--target` of the narrow one | Queries from the address in it only | None | netns; cargo, device-discovery |
| E02-REQ-82 | The list of addresses | Labels, one IP with two netmasks, a point-to-point one, 127.* outside `lo` | 2.1.3's list | None | cargo, airos-tui-io |
| E02-REQ-83, 87 | No address | Table, `--json` and `--active-scan`, `en` and `es`; `localhost`; a target that is not valid | Equal outputs and exit codes; the text once, before searching; none of the causes | Exit 1; 0; 2 | programs |
| E02-REQ-83 | No address, a CDP announcement | `--discover --listen 2` | The text, and the antenna | Exit 0 | netns |
| E02-REQ-83 | Addresses that cannot be read | One address, with a label that is no interface's name | It searches and gives the usual causes, without the text | None | netns; cargo, airos-tui-io |
| E02-REQ-84, 87 | A web that sends a byte every 2 s | Beside an antenna | Equal lists; both programs end by themselves | Asked again, then given up | programs |
| E02-REQ-84 | The same in its body, in a header, over TLS | `--debug` | Two `TimeoutError` for each, at 15 s | Given up | netns |
| E02-REQ-84 | A TLS handshake that comes byte by byte | Either caller | `Timeout` after the time of one read | Given up | cargo, airos-tui-io |
| E02-REQ-84.2 | An `AirOS` request | Its answer takes 16 s, with no read over 8 s | Answered whole | None | cargo, airos-tui-io |
| Decision | Names and `debug.log` | Each character of 2.1.3's two sets, and those beside them | A space; the others stay, the tab in `debug.log` too | None | cargo, device-discovery and airos-tui-io |

</frozen-after-approval>

## Code Map

Read on 2026-12-20 at `9f02f33`. "Run" says what was seen by running it.

- `8abc98f` on `rust-port` -- conflicts only in `tests/run.py`, its list of suites (`git merge-tree`). `d18346a` changes one line, which here is `airos_tui/core/version.py`'s
- `airos_tui/device/discovery.py`, `__all__` -- lacks 2.1.3's public names, which `tests/test_layers.py` asks for: `ANSWER_SECONDS`, `LOOPBACK`, `SIOCGIFCONF`, `SIOCGIFNETMASK`, `no_address_for`
- `rust/crates/airos-tui-io/src/interfaces.rs` `local_ipv4` -- nix's `getifaddrs`, first address of each name; an empty list also when it cannot read. Run, glibc: `getifaddrs` gives every address in the kernel's order, with its label as the name and each one's own netmask
- `rust/units/device-discovery/src/port/plans.rs` `query_plan`, `local_for`, `target_range`; `packets.rs` `plain` -- to change. `scan_ranges`, `scan_addresses` and `local_iface_for` already take several addresses for one interface: leave them
- `rust/crates/airos-tui-io/src/discovery.rs` `discover`, `ask` -- one query for each entry of `through`
- `rust/crates/airos-tui-io/src/http.rs` `Request`, `request`, `exchange`; `tls.rs` `open` -- the time is each read's. `Request` is made in `active.rs` `get`, `airos.rs` and `tests/common/mod.rs`. Run: beside a body and a handshake that never end, the Rust is still there at 45 s; 2.1.3 ends in 32 s and 18 s
- `rust/crates/airos-tui-io/src/debug.rs` `entry` -- makes the lines that the Python's `debug_request` makes; `core-debuglog`'s port does not change
- `rust/airos-tui/src/discover.rs` `run`, `checked`, `announce`, `show` -- `cli_discover`
- `rust/units/{core-debuglog,device-client,device-discovery}/recorded-from.json` -- the only three that hash a file that changes. No unit depends on `core-debuglog`'s crate; `device-discovery` depends on `device-client`'s
- `tests/_common.py` `program`, `PYTHON_SIM_ONLY`; `tests/_apart.py` `serve`; `tests/test_harness.py` `PROGRAM_CHECKS` -- reuse. The Rust simulator takes 127.0.0.0/8 only, and the suite's antenna is at 192.168.1.5
- `.github/workflows/{tests,release-rust}.yml` -- where `test_neighbors_netns.py` runs with the Rust program

## Tasks & Acceptance

**Execution:**
- [x] the Python: cherry-pick `8abc98f`; `core/version.py` to 2.1.3 in a commit of its own; `__all__`
- [x] `airos-tui-io/src/interfaces.rs` -- `read_ipv4`, every address, or none when they cannot be read; `local_ipv4` over it
- [x] `device-discovery/src/port/{plans,packets}.rs`, its `domain.py` and live tests -- `query_plan`, `once_per_network`, `on_loopback` with the resolver as a parameter, `plain`
- [x] `airos-tui-io/src/{http,tls,active,airos,discovery,debug}.rs` and tests -- a limit for the whole exchange, which only the active search gives; the handshake's; one query for each network; the log's control characters
- [x] `airos-tui/src/discover.rs`, `airos-tui-catalog/locales/es.json` -- the text, in the place of the causes
- [x] record and gate `core-debuglog`, `device-client` and `device-discovery`, in that order
- [x] `tests/test_networks_netns.py`, `_common.py`, `test_harness.py` -- `AIROS_TUI_BIN`, what is the Python's alone left to it, and an antenna of the suite's own, so that it skips nothing with the Rust simulator
- [x] `tests/compare_programs.py` -- both situations
- [x] both workflows and `AGENTS.md` -- the suite with the Rust program, beside `test_neighbors_netns.py`
- [x] `docs/design.md` (names, the suite), AD-41, C8, C15
- [x] once: the published 0.1.0 in the Rust program's place
- [x] the push, after the yes; its CI and the release's run

**Acceptance Criteria:**
- E02-REQ-86: WHEN the push arrives, `rust-port` shall have the Python 2.1.3 and the Rust that does the same.
- E02-REQ-86.1: `rust/audit.jsonl` shall have a passing gate of this story for each of the three units, in dependency order, and CI's `diff` shall be green.
- E02-REQ-86.2: AD-41 shall say every IPv4 address of each interface; C8, a limit for the whole exchange that only the active search gives.
- E02-REQ-87: WHEN the published 0.1.0 takes the Rust program's place, `compare_programs.py` shall exit with 1 in both situations and the suite shall fail in the second network.

## Implementation Notes

Where and how to work (2026-12-20):

- In `/home/kali/src/airos-tui`, branch `rust-port`. No commit and no push: `git cherry-pick -n 8abc98f`, then the version by hand, and the tree stays uncommitted for the review. The orchestrator makes the commits.
- The computer is on battery, with 4 cores and under 4 GB of memory. The orchestrator runs `gate`, the battery and `--e2e` later, with the charger on: leave those tasks open, and everything ready for them (`rust-anything record` and `sh rust/unit.sh UNIT build diff` for the three units). The check with 0.1.0, the push and what follows are the orchestrator's too.
- Debug builds only, and one `cargo` or `rust-anything` at a time: two compete for memory and for locks. Short tests that share no port, no file and no build may run together. Nothing edits the tree while a suite or a comparison runs.
- Wait for the result that is needed (a process that ends, a port that answers), never for a fixed time.
- `device-discovery` is recorded as its `domain.py` says, with a temporary `XDG_DATA_HOME` and `--sandbox`; how the other two were is in their `domain.py` and in `rust/RULES.md`. `rust-anything.json`'s lines follow the module's, as in `beedf63`; `no_address_for` goes with the functions that stay in Python, with its reason.
- `/tmp/opencode/story2-14/slow.py` (run as `python3 slow.py /tmp/opencode/story2-14 "$PWD"`) puts 2.1.3 and the debug build beside a body and a handshake that never end: to read and to run, not to keep. Other temporary files go in that folder too.
- What a test of today fixes and the matrix changes may change with it (`the_interfaces_are_the_pythons` has the first address of each interface), and the report says which and why. No other expected value changes.

From the build (2026-12-20):

- The connection and its times are a module of their own, `airos-tui-io/src/wire.rs`.
- Expected values that changed: `the_interfaces_are_the_pythons` (every address, and more steps), `control_characters_are_spaces` (2.1.3's set), `its_limits_are_the_pythons` (the 15 s), what `device-discovery`'s recording must hold (its domain has the new characters) and `test_harness.py`'s list of what runs the program.
- Found on the way, and corrected by the orchestrator: a TLS record that comes byte by byte had the time of a read for each byte, also in `AirOS`, where Python's `ssl` gives it to the whole record. It is the handshake's fault in another place, and `docs/design.md` does not list it. `a_record_that_comes_byte_by_byte_is_left_after_the_time_of_one_read` asks with both programs: without the correction the Rust took the answer after 29 s, and the Python gave up after its 5 s.
- The published 0.1.0 (its SHA-256 checked) in the Rust program's place, once: `compare_programs.py` exits with 1, as it differs in nine of the cases with no IPv4 address and beside the web that never ends; `test_networks_netns.py` fails in the second network, and in every other situation that 2.1.3 corrected.
- Verified on the final tree: the workspace's tests (223), both namespace suites with both programs, the four comparisons with no difference, the goldens, 19 of 19 in the three gates, and the battery with `--e2e` (2782 OK, 0 FAIL, 0 skipped). The review's fixes changed no byte of the stripped debug binary that the suites and the comparisons had proved.
- Pushed to `rust-port` on 2026-12-20, with the maintainer's yes: `f1b8047`, `4f58dd5` and `c588cb3`. CI's run 50587781141 is green in its five jobs, with Python 3.10 among them, and the release's run 50587781231 in both architectures: the static binaries pass `test_networks_netns.py` and the comparisons. It left no draft.

## Plan Change Log

## Review Triage Log

The quick lens, 2026-12-20:

| Finding | Verdict | Route | Evidence |
|---------|---------|-------|----------|
| `tests/tls.rs`: the records' test listens on 127.0.0.103 | low | patch | `rust/RULES.md` keeps 127.0.0.160 to 127.0.0.199 for these tests, and `test_discovery.py` searches 127.0.0.96/28. No port in common today: they are the system's choice. The orchestrator wrote it |
| `tests/tls.rs`: "with less for it all" does not prove it | low | patch | It only asks for a `Timeout`, which comes after 30 s too if `for_one_step` forgets the end of the whole |
| C8 and `error.rs` tell `Timeout` as "no byte, in time" | low | patch | A whole exchange past its limit, and a handshake or a record that comes byte by byte, are a `Timeout` with every byte in time |
| `rust/audit.jsonl` has no gate of this story | false | | They are this story's open task, run after the review and before any commit: a gate before it would be stale with any fix |
| The proof with the published 0.1.0 is not told | false | | An open task too, not a fault of the code; its result is in the notes above |
| `arch-epic`, "Where each part is proved": only `test_neighbors_netns.py` is told as run with the Rust program | low | patch | Both workflows run `test_networks_netns.py` with it too, as `docs/design.md` and `AGENTS.md` say: who reads the table would look for the proof of C15's networks in the wrong place |

## Design Notes

- **Addresses:** the name is the label up to its `:`. With addresses outside 127.0.0.0/8 and none of them of an interface, they "cannot be read", as in 2.1.3. The text needs that apart from "there is none", so `run` reads once and keeps the `Option`.
- **The whole exchange:** a reader over the connection gives each read the smaller of `read_timeout` and what is left. It goes under TLS, so HTTP and HTTPS share it, and the handshake's end is the nearer of the two.
- **Tests of time:** each expects a timeout from a peer that never ends, so a slow computer changes nothing. The 16 s one has 2 s between bytes.
- **The order of the lines** is the Python's: the text goes after the target is accepted and before the sockets of CDP and LLDP, whose own message may follow.

## Verification

**Commands:**
- `cargo fmt`, `clippy -D warnings` and `cargo test --workspace --locked` in `rust/`, and in the three units -- expected: clean
- `sh rust/unit.sh UNIT build diff gate`, for the three -- expected: 19 of 19
- `AIROS_TUI_BIN=$PWD/rust/target/debug/airos-tui python3 tests/test_networks_netns.py`, and `test_neighbors_netns.py` -- expected: `FAILURES: none`; also `test_networks_netns.py` with no variable and with `AIROS_SIM=rust`
- `python3 tests/compare_programs.py`, `compare_journals.py`, `compare_random.py`, `compare_sims.py` -- expected: exit 0
- `python3 -u tests/run.py --e2e`, once at the end, with the charger on -- expected: 0 FAIL
