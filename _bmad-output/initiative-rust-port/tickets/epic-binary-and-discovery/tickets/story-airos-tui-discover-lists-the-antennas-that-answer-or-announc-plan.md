---
title: "airos-tui --discover lists the antennas that answer or announce themselves"
type: feature
ticket: '7'
created: '2026-12-18'
status: done
baseline_revision: '8a18006202e5c50826b8f4035dfebc82bc70da41'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick, high-risk-adversarial, high-risk-edge-cases, high-risk-verification-gaps]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/tickets/story-airos-tui-discover-lists-the-antennas-that-answer-or-announc.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml, rust/RULES.md, airos_tui/cli.py, airos_tui/device/discovery.py, airos_tui/screens/discovery.py, tests/test_neighbors_netns.py, docs/design.md, .github/workflows/tests.yml, AGENTS.md]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E02-REQ-30, E02-REQ-31, E02-REQ-33, E02-REQ-34, E02-REQ-35, E02-REQ-36, E02-REQ-40, E02-REQ-41, E02-REQ-42, E02-REQ-43, E02-REQ-44, E02-REQ-45, E02-REQ-46, E02-REQ-47, E02-REQ-48, E02-REQ-49, OKR-1, INV-1, INV-3, INV-4, INV-6, INV-7, INV-8, INV-9

**Problem:** The port has units and an I/O crate, but no program that a person can run.

**Approach:** Add discovery's sockets to `airos-tui-io` (Ubiquiti, CDP and LLDP), and on them the `airos-tui` binary with `--discover` and C14's command line. Compare what both programs print with a new `tests/compare_programs.py`, and run `tests/test_neighbors_netns.py` on the Rust one, both also in CI.

## Boundaries & Constraints

**Always:** INV-1 — the Python's datagrams, through the same interfaces and at its times. INV-3 — every search of a test in a network namespace or on 127.0.0.0/8. INV-4 — `debug.log` and `last-error.txt` 0600. INV-6 — one executable. INV-7 — no `unsafe` written by us, clippy clean. INV-8 — only the user's networks, or the target. INV-9 — each text in English and Spanish.

**Never:** promiscuous mode; `--discover` with no target outside a namespace; `--active-scan`, `--ports`, the hint that names `--active-scan`, and the suite's ARP case (2.8); `tests/compare_journals.py` (2.9); the release profile, the musl build and `bench.py` (2.10); the screens (E03); a change in a unit, in the Python program, in the simulator, or in `test_neighbors_netns.py` without `AIROS_TUI_BIN`; an abbreviated option; a push without the maintainer's yes right before it.

**Decided by the maintainer (2026-12-18):**

- The new texts, beside C14's; the rest are the Python's msgids:

  | Text (msgid) | Spanish |
  |---|---|
  | `Finds the Ubiquiti airMAX antennas (airOS 8 and 6) of your networks.` | `Busca las antenas Ubiquiti airMAX (airOS 8 y 6) de tus redes.` |
  | `--target`'s help without its last sentence, on screens that this version lacks | the same, in Spanish |
  | `Something went wrong in this program. The details are in {path}.` | `Algo ha fallado en este programa. Los detalles están en {path}.` |
  | `The list could not be written: {error}` | `No se pudo escribir la lista: {error}` |

- Two known differences, for `docs/design.md`: when the list cannot be written, status 1, where the Python gives 120 and the lines of an internal error; and a target's name with letters of another alphabet than Latin, Greek or Cyrillic is told as one that cannot be resolved (2.6's limit).

**Decided by the maintainer after the review (2026-12-18):** a name is resolved with `dns-lookup` 4.0.2 (and the `socket2` that it takes), which asks for IPv4 alone as the Python does: the standard library asks for IPv6 too, and then a name with IPv6 alone in `/etc/hosts` did not resolve.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Kept by |
|----|----------|--------------|---------------------------|---------|
| E02-REQ-33, 43, 43.1 | same list | the simulator's antenna at `--target 127.0.0.1`, as a table and with `--json` | both programs' standard output equal but for the uptime, standard error equal but for the `--active-scan` hint; status 0 | `compare_programs.py` |
| E02-REQ-33.1 | every network | no target, `--listen 0`, two veth pairs, one end with two addresses | one query through each, from that end's first address | namespace suite |
| E02-REQ-33.1 | interfaces (namespace) | none; two addresses; a first address with a label; a 127.* one; an interface down | the Python's `local_ipv4` | `airos-tui-io` (live) |
| E02-REQ-33.2 | a range elsewhere | `127.0.0.0/29`, a listener on each address, one that answers, `--timeout 15` | the silent ones asked twice, the other once; the same list | `compare_programs.py` |
| E02-REQ-33.3 | bad targets | `10.0.0.0/8`, `10.0.0.0/33`, `::1`, `http://[x`, a name that does not resolve, `a..b`, a 64-letter label | the Python's text, status 2 | `compare_programs.py` |
| E02-REQ-34, 34.1, 35, 49.1 | CDP and LLDP | the namespace suite with `AIROS_TUI_BIN` | the Python's checks; no device twice; while it listens, the four groups on each interface but `lo`, and no interface promiscuous | namespace suite |
| E02-REQ-36 | no privilege | `--listen 3`, without `CAP_NET_RAW` | the Python's message, the list, status 0 | `compare_programs.py` |
| E02-REQ-40, 44 | Ctrl+C | `--timeout 600`, one SIGINT after the second query | the list long before its time, the Python's message, status 0 | `compare_programs.py`; the 0.5 s by hand: no test limits a time under 5 s |
| E02-REQ-40 | Ctrl+C ignored at its start, as a script's `&` leaves it | one SIGINT during a search | it goes on to its end, as the Python | `compare_programs.py` |
| E02-REQ-41 | second Ctrl+C | a process of the tests that waits, with the program's handler | status 130 | `cargo test` |
| E02-REQ-42, 42.1 | options | `DEVICE` alone and with `--target`; `--name value`, `--name=value`; `--timeout x`, `--timeout` last or before another option, `--disc`, `--json=1`, `--lang fr`, a second DEVICE, `--active-scan` | `--target` wins; the same search; the option named, status 2 | `cargo test` |
| E02-REQ-42 | odd times | `--timeout` `nan`, `-1`, `0` and `1e-3`; `--listen -1` | the Python's result: it ends at once | `compare_programs.py` |
| E02-REQ-43 | closed output | standard output a closed pipe, and a full disk | no panic; status 1; with the full disk, why | `cargo test` |
| E02-REQ-44, 45 | nobody | `127.0.0.9`, `--timeout 1`, with `--lang es`, `AIROS_LANG=es`, `LANG=es_AR.UTF-8` | `No respondió ninguna antena airOS en 127.0.0.9.`, status 1 | `compare_programs.py` |
| E02-REQ-45 | `--help` | `--lang en`, `--lang es` | each option of this story, in that language, status 0 | `cargo test` |
| E02-REQ-46 | `--version` | an unreadable Data folder, `AIROS_LANG=es` | `airos-tui <version>`, status 0, before anything is read | `cargo test`; the order, by reading: no output shows it |
| E02-REQ-47 | no search | no arguments; `--json`; `--debug` | C14's text in both languages, status 2; no `debug.log` made | `cargo test` |
| E02-REQ-30, 30.3 | debug log | `--debug`, with `XDG_DATA_HOME` a folder, and a file | its path at the end; the Python's reason and status 1 | `compare_programs.py` |
| E02-REQ-31 | panic | planted in a worker, and in the main thread | `last-error.txt` 0600, its path told, status 1 | `cargo test` |
| E02-REQ-43.2 | a difference | `--rust-flags "--timeout 0"` | `compare_programs.py` ends with 1 | CI's step |
| E02-REQ-49.2 | an old program | a source newer than the binary, gone, or no list of them | the suite and the script fail before they search, and say how to build it | `test_harness.py` |

</frozen-after-approval>

## Code Map

Measured on 2026-12-18 in network namespaces, with a probe crate in `/var/tmp/airos-tui-story2-7/probe/` (a help, not code to copy blindly). **[run]**: run there; **[read]**: read.

- **The Python's flow** **[read: `cli.py:34-143`, `603-680`]**: target, its problem, sockets, the notices on standard error, a thread for each search, the merge, the list. `--lang` is read before the parser.
- **Interfaces** **[run]**: nix's `if_nameindex`, and for each the first `getifaddrs` IPv4 entry *of that same name*, without 127.*: equal to `local_ipv4`, also when the first address has a label (`w0:x`): the Python then takes the next one. `nix` features: `net`, `poll`, `socket`, `uio`.
  - musl's `if_nameindex` may list the labels too (`unverified`: its source could not be fetched). The kernel refuses a `:` in a name **[run]**, so leave out those that have one.
- **The query** **[run]**: `sendmsg` with `ControlMessage::Ipv4PacketInfo` (index, the interface's address as `ipi_spec_dst`) from a `UdpSocket` bound to `0.0.0.0:0` with broadcast on: the Python's source, destination and bytes on each link. `libc` comes from `nix::libc`.
- **Its times** **[read: `discovery.py:305-342`; run]**: the query is due 0.8 s after the last, but looked at after each wait of 0.25 s, so it leaves every 1.0 s. In a range, the n-th of `2·N` leaves at `n · 0.8 · timeout / 2N`, with waits of 0.02 s; one that answered is not asked again.
- **The packet sockets** **[run]**: `rustix::net::socket_with(PACKET, RAW, CLOEXEC, eth::LLDP | eth::P_802_2)`; `use nix::{libc, setsockopt_impl, sockopt_impl}` and `sockopt_impl!(AddMembership, SetOnly, libc::SOL_PACKET, libc::PACKET_ADD_MEMBERSHIP, libc::packet_mreq)`, under `#![forbid(unsafe_code)]` and clippy; `recvfrom::<LinkAddr>` gives `ifindex()` and `pkttype()`. The same 16 groups as the Python on four interfaces, promiscuity 0; without `CAP_NET_RAW`, `PermissionDenied`.
- **Names** **[run]**: `to_socket_addrs` gives IPv6 first or alone (`localhost`, `::1`): keep the first IPv4, and with none, a `socket.gaierror`. `a..b` and a 64-letter label are the Python's `UnicodeError`: `idna::encode` tells them. Both classes give the same text.
- **Ctrl+C** **[run]**: signal-hook's `Signals` on a thread, and `process::exit(130)` at the second. Python leaves SIGINT alone if it was ignored at its start; signal-hook does not, so look first at `SigIgn` in `/proc/self/status` (bit 1). The Python shows its list 0.34 s after the signal.
  - A script started with `&` has SIGINT ignored, and so do its children: `compare_programs.py` sets `default_int_handler` first, as `test_actions.py:1107` does.
- **The Python's exits** **[run]**: `Could not save …/debug.log: Not a directory`, status 1; a closed pipe or a full disk, 120. `println!` would panic there.
- **To reuse** **[read]**: `device-discovery`'s `plans`, `packets`, `device` and `texts`; `core-config`'s `py_float`; `device-limits`' `fmt_g` (`f"{x:g}"`); `core-i18n`'s `tr`, `detect_language`, `set_language`, `install`; `airos-tui-io`'s `Stop`, `SystemClock`, `debug`, `panic`, `DataDir`, `idna`, `http.rs`'s `strerror`; the `common` of its tests (`outside`, `python`, `run_child`).
- **Python's JSON** **[read]**: `serde_json::to_string_pretty` writes `json.dumps(…, ensure_ascii=False, indent=2)` byte for byte on these values.
- **Is the binary old** **[read: `tests/_binary.py`, `test_harness.py:197`]**: `_binary.py` knows the simulator alone, through `DEBUG`, `BUILD` and the `.d` beside the binary. `compare_sims.py:674, 1088-1097` is the model for the namespace, the tools that are missing and the exit codes.
- **The catalog's test** **[read: `rust/airos-tui/tests/catalog.rs`]** already lets `airos-tui/Cargo.toml` take the catalog, and needs each new msgid in `es.json`.

## Tasks & Acceptance

**Execution** (the first three make the thinnest path: a target, its answer, the table):
- [x] `rust/crates/airos-tui-io/src/discovery.rs`, `Cargo.toml`, `rust/Cargo.lock` -- the interfaces, the resolver and the Ubiquiti search -- E02-REQ-33, 40
- [x] `rust/airos-tui/{Cargo.toml,src/main.rs,src/lib.rs,src/cli.rs,src/discover.rs}` -- the command line, the search and its output -- E02-REQ-30, 31, 40 to 47
- [x] `rust/crates/airos-tui-catalog/locales/es.json` -- C14's text and the new ones above -- INV-9
- [x] `rust/crates/airos-tui-io/src/neighbors.rs` -- CDP and LLDP -- E02-REQ-34 to 36
- [x] `rust/crates/airos-tui-io/tests/discovery.rs`, `rust/airos-tui/tests/cli.rs` -- the matrix's `cargo test` rows
- [x] `tests/_binary.py`, `tests/_common.py`, `tests/test_harness.py` -- the program's binary beside the simulator's -- E02-REQ-49.2
- [x] `tests/test_neighbors_netns.py` -- `AIROS_TUI_BIN`, the groups, the two veth pairs; the ARP case says that it waits for 2.8 -- E02-REQ-33.1, 49
- [x] `tests/compare_programs.py` (new) -- its rows; exit codes 0, 1 and 2 as `compare_sims.py` -- E02-REQ-43.2
- [x] `.github/workflows/tests.yml`, `AGENTS.md` -- the `rust` job builds `airos-tui`, runs both and sees the comparison fail; both named in AGENTS.md -- E02-REQ-43.2, 49
- [x] `docs/design.md` -- the names of a static binary, with `antenna.local`; the two differences above; how to run both scripts -- E02-REQ-48
- [x] (orchestrator) the local checks below, the 0.5 s of E02-REQ-40 by hand, and a search that joins three groups to see the suite fail

**Acceptance Criteria:**
- E02-REQ-46 (OKR-1): `airos-tui --version` shall print before the code installs the catalog, the panic hook or anything that reads a file.
- E02-REQ-35: No code shall ask for `PACKET_MR_PROMISC`.
- INV-7: `#![forbid(unsafe_code)]` shall head both crates and the binary.
- INV-1: The 3 s search of one target shall leave three queries, as the Python's.

## Implementation Notes

- **Outside the plan's list of files:** `airos-tui-io`'s `DataDir::create` said `File exists` where the Python says `Not a directory`, with `XDG_DATA_HOME` at a file (E02-REQ-30.3): it no longer creates a parent that is there (`src/data.rs`, and its test). `strerror` went from `http.rs` to `error.rs`, public, beside a new `Error::from_io`.
- **A worker that fails** (no panic): Ubiquiti discovery's is told with the Python's msgid `Error: {error}`, and ends with 1 and no list. CDP and LLDP's is told with the Python's "CDP and LLDP were not listened for ({error}). …", and the list comes with Ubiquiti discovery's answers alone, as that text says: what it had heard is dropped (`Found::clear`). One that panics goes on in the main thread (`resume_unwind`).
- **`airos_tui::guarded` wraps everything after `--version`**, with the hook already in, and once more the search alone: a panic there still tells where the debug log is.
- **The debug log's path** is in a static of `airos-tui` from its start until it is told, so the second Ctrl+C and the end of the search tell it once between them.
- **A flag with a value** (`--json=1`) is told as `unrecognized arguments: --json=1`: argparse's own text for it has no Spanish in the catalog.
- **A list that cannot be written** is told on a closed pipe too, not only on a full disk. `--help` and `--version` end with 1 there, and say nothing.
- **Both checks refuse an old binary that `AIROS_TUI_BIN` names**, unlike `compare_sims.py` with `AIROS_SIM_BIN`. `compare_programs.py` asks the same of the simulator.
- **The namespace suite's new checks** run with `AIROS_TUI_BIN` alone. The one of the two links runs the Python program too, beside the Rust one.
- **Seen by hand after the review**, in a namespace: with the listening's `poll` made to fail (`prlimit --nofile=1` on the program as it listens), it tells `[Errno 22] Invalid argument`, and the list comes with status 0. No test keeps it. And with `v0` down, the default route through `w0` of the namespace suite's last case does carry a broadcast: none leaves because the program sends none.
- **Measured by hand** in a namespace, with nothing else running: the 3 s search leaves three queries, at 0, 1.01 and 2.03 s (the Python, at 0, 1.02 and 2.02 s); the list comes 0.05 to 0.23 s after Ctrl+C in six tries (the Python, 0.21 to 0.69 s).
- **Orchestrator (2026-12-18, on battery with the maintainer's yes):** on the final code, fmt; clippy of the workspace; `cargo test --workspace --locked`, 205 tests in 34 binaries (it was 186 in 31), and the ignored ones run as children of others; the namespace suite with the Rust program and with the Python one; `test_harness.py`, `test_layers.py`, `test_i18n.py` and `ruff` on the files touched (the repository's other 55 notes of `ruff` 0.17.8 are older); `compare_programs.py`, 30 cases, no difference, and 15 with `--timeout 0`; on CPython v3.12.3's library, CI's, `airos-tui-io`'s 46 tests before the patches and `discovery.rs`' 5 after them, the suite and the script; `capture.py --check`, 103 cases and 24 defaults; `compare_sims.py`, 13,009 requests to 200 devices, no difference, the digest of always; `AIROS_SIM=rust python3 -u tests/run.py --e2e`, 2444 OK, 0 FAIL, 6 skipped. `cargo tree` has no tokio, pnet, clap or aws-lc, and the program asks for no symbol of Python's; the `grep`s find no promiscuous mode, `unsafe` or `println!`. The real Data folder kept its files, modes, sizes and times.
  - **By hand:** in eight searches with `--listen 600`, the program had ended 0.07 to 0.22 s after Ctrl+C. With one group less, `0180c2000003`, the namespace suite failed in the check of the four groups and in no other.
- Commit `53ad63e`, pushed to `rust-port` with the maintainer's yes (with `0801b02` and `8a18006`). CI run 50422484474, green in its five jobs at the first try: in `rust`, on both architectures, the namespace suite with the Rust program, and `compare_programs.py` with its 30 cases equal and, with `--timeout 0`, 15 different; `suites-rust-sim` 2375 OK, 0 FAIL, 6 cases skipped.

## Plan Change Log

## Review Triage Log

Four lenses: quick (Q), adversarial (A), edge cases (E), verification gaps (G). 40 findings in 25 rows: 0 high, 11 medium, 14 low; 2 rejected, 1 deferred; 0 false, 0 maybe-false. One row was the maintainer's to settle, without reverting the code.

| ID | Finding | Verdict | Evidence | Route |
|----|---------|---------|----------|-------|
| Q1, E9 | A panic outside `discover::run` gives no report, or says nothing, and ends with 101 | medium | read: `main` has no `catch_unwind`, and the hook goes in with `search`; E02-REQ-31 | patch |
| Q2, E3 | With a report that cannot be written, the message names a file that is not there | low | read: the hook drops the error. It takes a panic and an unwritable folder at once, and the fix a new public state | rejected |
| Q3, A1, E10 | A failure of the CDP and LLDP worker loses what Ubiquiti discovery found | medium | read: `cli.py:110` does not catch it, so the Python lists them. The plan's note was wrong | patch; the note corrected |
| Q4, A4 | A second Ctrl+C with `--debug` does not tell the log's path | low | read: `cli.py:676` tells it in its `finally`; E02-REQ-30 | patch, test |
| Q5, A11 | `--timeout -inf` is taken, and `-5x` is told as no value | low | run: argparse of 3.15.3 takes `-\.?\d`, or what has a space | patch, test |
| Q6, A12, E4 | `-hx` is told as `-h=x` | low | read: `flag` always writes `=` | patch, test |
| Q7, A9, E7 | The hint of `--active-scan` is taken out of the Rust's output too | low | read: `comparable` | patch |
| A2, E2 | A name is asked over IPv6 too | medium | run: the Python gives 127.0.0.1 for `ip6-localhost`, the Rust only `::1` | intent_gap, settled: `dns-lookup`; patch, test |
| A3, E5 | The notice offers Ctrl+C before its handler is there | low | read: `discover.rs` | patch |
| A5 | No test stops the listening with Ctrl+C | medium | read: both cases with SIGINT have a target and no `--listen` | patch: test |
| A6, G8 | No test leaves a worker behind | medium | read: `ask` with an address always ends by itself | patch: test |
| A7, G1 | Nothing keeps how often the query leaves | medium | read: `asked` is gathered and not bounded; INV-1's criterion was measured by hand alone | patch: a bound that a slow computer cannot break |
| A8 | CI's failed comparison differs in more than the list | low | read: the notice and the exit code differ too | patch: each difference alone, in `test_harness.py` |
| A10, E6 | `AIROS_TUI_BIN` reaches the battery | low | read: `run.py:192` | patch, test |
| A13 | About what the Python does too, older than this change | medium | read | deferred, in the maintainer's private notes |
| E1 | nix gives no address for a `sockaddr_ll` that is not 20 bytes long | low | read: nix 0.32.0; run: 20 bytes here. Old kernels and InfiniBand, where no antenna is heard: `unverified` | rejected |
| E8 | `test_harness.py` needs `unshare`, and `run.py` does not say so | low | read: its docstring | patch |
| G2 | Nothing keeps a range spread over its time | medium | read: `hear()` keeps no time | patch: test |
| G3 | Nothing keeps the 65 s by default | medium | read: the one search of every network has `--listen 0` | patch: test |
| G4 | Nobody heard is never seen | low | read | patch: test |
| G5 | The interface of an announcement is not looked at | low | read | patch: test |
| G6 | No answer ever comes from outside the range | medium | read | patch: test |
| G7 | A network of one's own is never the target, nor with its interface down | medium | read: INV-8; `ask`'s `general` | patch: test |
| G9 | No test has a search that fails without a panic | low | read | patch: test |
| G10 | No test closes standard error | low | read | patch: test |

## Design Notes

- **What each worker finds goes at once to a list that it shares with the main thread** (AD-41): devices by MAC, announcements by protocol and MAC, in the Python's order. The main thread waits for the workers or for the flag; with the flag set, 0.3 s more, and then it takes the list as it is. A worker held in a name's resolution is left behind.
- **Waits:** Python's 0.25 s is made of two halves that look at the flag, so the queries keep its times (INV-1) and no wait passes 0.2 s (C11).
- **A worker that panics, or Ubiquiti discovery's that fails,** ends the search with status 1 and no list, as the Python's traceback does. CDP and LLDP's that fails is told, and the list comes without it: the Python's list comes too (corrected after the review). The program's `main` runs under `catch_unwind`; the hook writes the report, and the main thread tells its path.
- **Parse, then speak:** the parser gives a value or a problem, with no text. Only then is the catalog installed, so `--version` reads nothing, and an error comes out in `--lang`'s language wherever it goes in the line.
- **The searches reach `discover::run` as closures**, so a test gives one that panics, with no switch in the released program.
- **No `first` and no `port`** in the Ubiquiti search: only E03's screens use them.
- **`compare_programs.py`:** each program of each case has a namespace and a simulator of its own, all cases at the same time, so the whole takes about as long as its longest one. It waits for the journal's second datagram before it sends SIGINT: by then the first answer is read.

## Verification

**Commands:**
- in `rust/`: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked` -- pass
- `AIROS_TUI_BIN=$PWD/rust/target/debug/airos-tui python3 tests/test_neighbors_netns.py`, and without the variable -- `FAILURES: none`
- `python3 -u tests/compare_programs.py` -- 0; with `--rust-flags "--timeout 0"` -- 1
- the live tests, the suite and the script on CPython v3.12.3's library -- pass
- `cargo tree -p airos-tui -e normal --no-default-features` -- no tokio, pnet or clap
- `python3 tests/test_layers.py`, `test_i18n.py`, `test_harness.py`; `ruff check` -- pass
- `capture.py --check`, `compare_sims.py`; `AIROS_SIM=rust python3 -u tests/run.py --e2e` -- 0 FAIL
- after the push: `gh run list --commit $(git rev-parse HEAD)` -- green in its five jobs

**Who runs what:** the implementer does every task but the one marked (orchestrator), in the working tree, and does not commit. It may run the crates' fmt, clippy and tests, the namespace suite, `test_harness.py` and `compare_programs.py`, one at a time. The maintainer allowed battery power for this story (2026-12-18): without the charger (`/sys/class/power_supply/axp22x-ac/online` is 0), it stops and reports when the battery is at 30 %, so that the orchestrator's checks fit. It runs no battery, `compare_sims.py` or workspace test, and never `--discover` outside a namespace unless its target is in 127.0.0.0/8. IF something does not behave as this plan says, THEN it stops at that point and reports it.
