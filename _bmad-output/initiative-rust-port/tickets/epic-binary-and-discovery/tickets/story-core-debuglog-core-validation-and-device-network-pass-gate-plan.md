---
title: 'core-debuglog, core-validation and device-network pass gate'
type: feature
ticket: '2'
created: '2026-12-17'
status: done
baseline_revision: 'd9aec3cfd329e7ff3963a871843ea2dd7a40c104'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/tickets/story-core-debuglog-core-validation-and-device-network-pass-gate.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, rust/RULES.md, airos_tui/core/debuglog.py, airos_tui/core/validation.py, airos_tui/device/network.py, AGENTS.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E02-REQ-10, E02-REQ-12, E02-REQ-13, E02-REQ-14, E02-REQ-15, E02-REQ-16, E02-REQ-18, E02-REQ-19, INV-2, INV-3, INV-4, INV-7

**Problem:** The debug log's redaction, the validation of values and the network page's model are still only in Python, and the units of discovery stand on them. `device-network` is the first unit that takes whole configurations.

**Approach:** Bridge the three modules on top of `core-config`, record each from a seeded domain with made-up values, port them, compare with live tests what does not cross, and gate them in order.

## Boundaries & Constraints

**Always:** INV-2 — done at the gate, in the order `core-config` (it changes), `core-debuglog`, `core-validation`, `device-network`. INV-3 — no traffic at all: these units have none. INV-4 — every secret, address and name in a recording is made up. INV-7 — no `unsafe`, clippy clean. What any Python function answers stays, and so do `core-config`'s recorded cases.

**Never:** a check of gate loosened; a port over its budget (464, 392 and 1,229 lines) or `core-config` over 785 without asking the maintainer; a file, a socket or a process opened by a unit; `start_debug`, `stop_debug`, `debugging`, `debug_request`, the 20 MB limit or the lock (2.5); `device-limits` and `device-client` (2.3); the network screens (E06); a push, or anything sent upstream, without the maintainer's yes right before it.

**Decided by the maintainer (2026-12-17), after the review:** a value of another shape than the program gives (an interface or PPPoE settings with keys missing or of another kind, headers that are not pairs of texts, a body that is neither text nor bytes) gives an error of the port's own, where the Python may raise another one or even answer. Every caller gives the right shape (read). `docs/design.md` widens story 1's entry, "a value that is no configuration of texts", to them.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Kept by |
|----|----------|--------------|---------------------------|---------|
| E02-REQ-10.1 | recording apart | `debug.log` of the real Data folder before and after | untouched, or still absent | by hand: a test cannot see the recording |
| E02-REQ-10.2 | each kind of secret | a configuration line, JSON, a form, a query, a hash, a cookie, `X-CSRF-ID`, `Authorization`; an uploaded file | `***` for each; only the file's size | `core-debuglog`'s recording, and a test that each kind is in it |
| E02-REQ-10.2 | odd names around a secret | `ñpassword`, `ſpass`, `commUNıTY`, a combining mark, letters of Unicode 17 | hidden or not, as the Python | the recording; `core-config`'s `tests/py.rs`, over every code point |
| E02-REQ-13, 13.1 | configurations | the recorded inputs; `netmode=router` | no `$object`; `net_mode` says `router` | `device-network/tests/network.rs` |
| E02-REQ-13.2 | held-out | gate's own seed | fresh inputs tried, and they match | gate |
| E02-REQ-15 | quick settings | a new SSID with and without `aaa.1.ssid`; the WPA2 key on an access point and a station; seeded configurations | the Python's `current`, `updates` and `apply`, in its order; its label, keys and validator | `core-validation/tests/quick.rs` |
| E02-REQ-15.1, 19 | `network` | `10.3.0.5` with `255.255.255.0`, with `255.0.255.0`, with a host mask, a prefix, `/0`; no address; from a test, which is another crate | `10.3.0.0/24`; none; … as the Python's `_network`, with its address and prefix length | `device-network/tests/network.rs` |
| E02-REQ-19 | what the units on top need of a network | pairs of networks and addresses | first and last address, size, whether it holds an address or overlaps another: as `ipaddress` | `device-network/tests/network.rs` |
| E02-REQ-16 | no `python3` | each live test binary run again by itself with an empty `PATH` | none of its live tests passes | a test in each binary |
| known difference | an N past `i64` in a key | `dhcpc.99999999999999999999.devname` | the error of `core-config`, through every function that looks for an index | `device-network/tests/network.rs` |

</frozen-after-approval>

## Code Map

Tried on 2026-12-17 in a scratch clone of `d9aec3c`: `/var/tmp/airos-tui-story2-2/trial/` (a help, not code to copy blindly). **[run]**: run there; **[read]**: read.

- **What `bridge` leaves out** (E02-REQ-14) **[run]**; those with *(no message)* it does not name:
  - `core/debuglog.py`: `start_debug`, `stop_debug`, `debug_request`; `_cookies`, `_is_text`, `_write` *(no message)*. It exports `debugging`, which only reads a global: `--keep` it. Exports: `hide_secrets`, `_headers`, `_body`.
  - `core/validation.py`: `Problem`, `QuickSetting`; `_v_psk`, `_v_txpower` *(no message)*. Exports: `_v_hostname`, `_v_ssid`, `_is_netmask`, `validate_value`.
  - `device/network.py`: `_rename_nat`, `_disable_dhcpc`, `_leave_pppoe`, `_drop_static_route_dns`, `_fallback`, `_not_an_ip`, `_fallback_problems` *(no message)*. It exports `_network`, which returns an `IPv4Network`: `--keep` it. The other 27 are exports. None changes its `Config` or returns one.
  - Every private one but `_write` runs under an export: the recordings reach them.
- **Domains** **[run]**, one `domain.py` a unit, all in the clone: 600, 1,200 and 5,800 cases, none threw. Coverage: `device-network` 357 of 357 lines and each of the 14 messages of `net_problems`; `core-validation` all but `QuickSetting`.
- **`core-debuglog`'s recording** **[run]**: `XDG_DATA_HOME=<scratch> rust-anything record rust/units/core-debuglog --messages --sandbox`. The scratch folder stays empty, and the real Data folder has no `debug.log`.
- **`\w` is not Python's** **[run, over every code point]**: the `regex` crate's lacks 5,572 that Python's has (`²`, `①`, `৴`) and takes 2,642 that it has not (combining marks). `[\p{L}\p{N}_]` lacks only the 4,657 that Unicode 17 added, in 27 ranges. A secret's name beside one of them would be shown. `\s` lacks U+001C to U+001F. With `(?i)`, Python's `i` also takes `İ` and `ı`; every other letter of the secrets' names agrees.
- **UTF-8** **[run]**: `String::from_utf8_lossy` gives what `decode("utf-8", "replace")` does, in seven broken texts.
- **`ipaddress`** **[read: CPython 3.15]**: the mask of `IPv4Network` may be a prefix (`24`, `024`), a netmask or a **host mask** (`0.0.0.255`); an address has no leading zeros, as `Ipv4Addr`'s parser.
- **To reuse** **[read]**: `core-config`'s `Config`, `find`, `indices`, `next_index`, `on`, `int`, `is_digits`, `Updates`, `Pattern`, its patterns; `core-i18n`'s `tr`, `n_`, `Arg`; `core-config/tests/common/mod.rs`.
- **`size`** **[run: `grep -c`]**: 141, 117 and 399 lines with their `__all__`, so gate allows 473, 401 and 1,247; the ticket's numbers are lower and rule. `core-config` takes 735 of 785.

## Tasks & Acceptance

**Execution:**
- [x] `rust/units/core-config/src/port/py.rs` (`Pattern`): `\w` and `\s` as Python's, where `\d` already is; `tests/py.rs`: `\w` over every code point -- E02-REQ-10.2
- [x] `rust/units/core-debuglog/`: bridge, domain, recording, port (`hide_secrets`, `headers`, `body`, `HIDDEN`, `DEBUG_BODY`), the test of the kinds of secret -- E02-REQ-10, 10.1, 10.2, 18
- [x] `rust/units/core-validation/`: bridge, domain, recording, port with `Problem`, `QuickSetting`, `QUICK_SETTINGS`, `QUICK_WIRELESS`, `SERVICE_PORTS`, `tests/quick.rs` -- E02-REQ-10, 15, 16
- [x] `rust/units/device-network/`: bridge, domain, recording, port with one `Network` type and one struct for an interface, `tests/network.rs` -- E02-REQ-10, 13, 15.1, 16, 19
- [x] (orchestrator) `sh rust/unit.sh UNIT build diff gate` on the four, in order; the local checks below

**Acceptance Criteria:**
- E02-REQ-10: WHEN the story ends, `rust/audit.jsonl` shall hold a passing 6.1.0 gate of the four units on their last code, each after its dependencies'.
- E02-REQ-12: Gate's `size` shall count at most 464, 392 and 1,229 lines, and 785 for `core-config`.
- E02-REQ-18: No file of the three units' `src/port.rs` and `src/port/` shall open a file, a socket or a process.

## Implementation Notes

- **Implementer (2026-12-17), with the charger, in the working tree; no gate, no battery, nothing committed.** Lines counted as gate counts them (this count gives 735 for `core-config` at `d9aec3c`, as its gate did):

  | Unit | `size` | Budget | `build` and `diff` | Fresh seeds 11 to 20, built module against the original (scratch script) |
  |---|---|---|---|---|
  | `core-config` | 747 | 785 | 4,400 of 4,400 | — |
  | `core-debuglog` | 166 | 464 | 830 of 830 | 8,300 of 8,300 |
  | `core-validation` | 201 | 392 | 1,202 of 1,202 (2 threw: `int()`'s 4,300 digits) | 12,020 of 12,020 |
  | `device-network` | 1,085 | 1,229 | 5,800 of 5,800; coverage 357 of 357 lines | 58,000 of 58,000 |

- **`bridge` left out exactly the Code Map's list**, with `--keep` for `debugging` and `_network`.
- **`\w`:** `[\p{L}\p{N}_]` lacks 4,657 code points, as the Code Map says, but in **26** ranges, not 27 (run over every code point). Also run: under `(?i)` the `regex` crate's `\w` also takes U+0345, which folds to ι, and Python's does not. So `core-debuglog`'s `_SECRET` keeps `(?i:…)` on its words alone, with `[iİı]` for Python's `i`. `Pattern::replace_all` takes a function as well (`regex::Replacer`), for `_cookies` and the `***` after a group.
- **The scratch sweep:** `hide_secrets` on every code point beside or inside eight forms of a secret's name, and `_body` of a form with every code point before and after `password`: the same as the Python.
- **The recording of `core-debuglog`:** `XDG_DATA_HOME=<scratchpad> rust-anything record rust/units/core-debuglog --messages --sandbox`. The scratch folder stayed empty, and `~/.local/share/airos-tui` has the same files and times before and after. Under `--sandbox`, `recorded-from.json` has no `coverage`, as in the trial.
- **`core-validation` was recorded with `--messages`** through `rust-anything record` directly: `unit.sh` takes no flag. The domain's docstring says `sh rust/unit.sh UNIT record` for the next time, which keeps it.
- **An interface or the PPPoE settings with a missing key** give the Python's `KeyError` for that key even where the Python does not read it, and a value of another kind gives an error of the port's own. No caller passes one: they come from `net_iface` and `pppoe_settings`.
- **Live tests:** `core-validation` 4, `device-network` 6, `core-config` 21. All pass on Python 3.15.3 and on a local CPython 3.12.16, as CI's runners have. Each binary that compares with Python fails without `python3`. `core-debuglog` has no live test: its test reads the recording.
- **After the review's patches (2026-12-17):** `core-config` 747, `core-debuglog` 171, `core-validation` 201 and `device-network` 1,101 lines. `device-network` was recorded again with a domain that makes masks and modes at random: 5,800 cases, 357 of 357 lines. `build` and `diff`: 830 of 830 and 5,800 of 5,800.
- **Run beyond the unit commands:** `rust-anything map --check` (exit 0) and a script that found the 39 msgids of the four ports in `airos-tui-catalog`'s `es.json`. The workspace's `cargo test` was left to the orchestrator.
- **Orchestrator (2026-12-17).** `sh rust/unit.sh UNIT build diff gate`, in order, 19 of 19 checks each, on the final code:

  | Unit | Cases | `size` | held-out |
  |---|---|---|---|
  | `core-config` | 4,400 of 4,400 | 747 of 785 | 821 fresh, 693 perturbed |
  | `core-debuglog` | 830 of 830 | 171 of 464 | 283, 100 |
  | `core-validation` | 1,202 of 1,202 | 201 of 392 | 184, 200 |
  | `device-network` | 5,800 of 5,800, 357 of 357 lines | 1,133 of 1,229 | 1,316, 950 |

  - **`device-network`'s first gate failed on `literals` alone** (in `audit.jsonl`): the port wrote whole the ten messages that `network.py` writes in pieces, one a line, and gate took eight of them for recorded values that the original never spells out. They are now `concat!` of the Python's own pieces, tried first in a scratch copy, and `literals` notes two (no placeholders) and passes, as `core-config`'s two. `rust/airos-tui/tests/catalog.rs` reads a `concat!` of literals as a msgid; a typo planted in one piece fails it.
  - **The rest:** the workspace's fmt, clippy and 144 tests; `map --check`; `test_layers.py`; the Data folder untouched (same files and times); `AIROS_SIM=rust python3 -u tests/run.py --e2e`, 2419 OK, 0 FAIL, 6 skipped.
  - **The charger was pulled after `core-config`'s gate; the maintainer said to go on without it** for this story's gates and battery (from 86 % to 79 %).
- Commit `8d62cd5`, pushed to `rust-port` with the maintainer's yes (with `d9aec3c`). CI run 50187531892, green in its five jobs. In `rust`, on both architectures: one unit's `target/` at a time (425 to 602 MB), every case of the seven units (247, 594, 694, 689, 4,400, 830, 1,202 and 5,800), 402 of 402 on both simulators, 13,009 random requests with the digest of always. `suites-rust-sim` 2350 OK, 0 FAIL, 6 cases skipped.

## Plan Change Log

## Review Triage Log

One lens (quick), 9 findings: 0 high, 1 medium, 6 low, 1 false, 0 maybe-false (and one latent, rejected). The two of wrong shapes are an intent gap, settled by the maintainer without reverting.

| ID | Finding | Verdict | Evidence | Route |
|----|---------|---------|----------|-------|
| Q1, Q2 | Interfaces, PPPoE settings, headers and bodies of another shape: an error of the port's own where the Python may answer | low | run: `pppoe_limits(cfg, {}, "v8")` is `(1518, 1518)`, `_headers([["Accept", 1]])` is `['Accept: 1']`; read: every caller gives the right shape, and the screen's PPPoE dict has no `k`, which the port does not need | intent_gap, settled: accepted; patch: `docs/design.md` |
| Q5 | E02-REQ-15's named scenarios are checked offline, not against the Python | medium | true: the live test draws random files | patch |
| Q3 | Helpers in `src/port.rs`, which `RULES.md` keeps for the exports | low | true: `pair`, `dict`, `tuple`, `interfaces` | patch |
| Q4 | `Network`'s fields are public: one with host bits or a prefix past 32 breaks it, and `size` overflows | low | true; later units build networks (C15) | patch: a constructor that normalizes, private fields |
| Q6 | The domain lists every value of `prefix_len` and `netmode_label` | low | true: 18 and 7 values (AD-36) | patch |
| Q8 | Two comments say more than the tests hold | low | true | patch |
| Q7 | `RULES.md`'s Regexes line still names only `\s` | low | true; its fix edits a rules file | deferred |
| — | `Pattern` does not rewrite `\D`, `\S`, `\W` or `\b` | low | true, and no pattern uses them | rejected: in the deferred note |
| — | No gate in `audit.jsonl` | false | the story's state: they come after these patches | rejected |

## Design Notes

- **`Pattern` is the one place** where a Python pattern becomes a Rust one. The ranges of Unicode 17 go there as a constant, and the test over every code point says when the `regex` crate no longer needs them.
- **`Network`** is an address and a prefix length (C15), with what `net_problems`, `shift_into` and discovery ask of it. `network(ip, mask)` gives `None` where the Python's `_network` does.
- **An interface is a struct in Rust**, and a `dict` only at the bridge, with the Python's keys in its order; `guessed` crosses only when it is true. What the `plan_…` functions give is `core-config`'s `Updates`, ready for `merge`.
- **The runner of the live tests is copied** into each unit: a unit takes no file from outside its crate (AD-35).
- **A bytes value** is read where `_body` crosses, not in `core-config`'s `Kind`: no other unit of this story has one, and that budget is short.

## Verification

**Commands:**
- `sh rust/unit.sh UNIT build diff gate`, in order -- `Gate passed.` four times
- each of the four units: fmt, `cargo clippy --all-targets` with and without `--features python-module`, `cargo test` -- pass; `rust-anything map --check`
- in `rust/`: `cargo test --workspace --locked` (its catalog test reads the units' texts) -- pass
- `python3 tests/test_layers.py`, then `AIROS_SIM=rust python3 -u tests/run.py --e2e` -- 0 FAIL
- `stat ~/.local/share/airos-tui` before and after the recordings -- the same
- after the push: `gh run list --commit $(git rev-parse HEAD)` -- green in its five jobs

**Who runs what:** the implementer does every task but the one marked (orchestrator), in the working tree, and does not commit. It runs no `gate` and no battery. It may run, one command at a time, each unit's fmt, clippys and tests and `sh rust/unit.sh UNIT build diff`. Long runs only while `/sys/class/power_supply/axp22x-ac/online` is 1. The lines of each port, counted as gate does (no blank lines, no comment lines, `src/port.rs` and `src/port/`), go in its report; over a budget, it stops. IF something does not behave as this plan says, THEN stop at that point and report it.
