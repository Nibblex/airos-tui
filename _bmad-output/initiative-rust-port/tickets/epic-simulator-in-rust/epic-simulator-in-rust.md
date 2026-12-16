---
type: epic
title: "Simulator in Rust"
parent: initiative-rust-port
covers: [E01, CAP-1]
okrs: []
invariants: [INV-1, INV-2, INV-3, INV-4, INV-5, INV-6, INV-7, INV-8, INV-9]
sources: [_bmad-output/initiative-rust-port/initiative-rust-port.md]
companions: [_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml]
after: []
refined: true
risk: high
---

# Simulator in Rust

## Description

The simulator that every test runs against becomes `airos-tui-simulator` in Rust, for airOS 8 and airOS 6, proved against the Python simulator ([PRD, E01](../../prd-rust-port/prd-rust-port.md#e01-simulator-in-rust)). The epic also opens the Rust side: rust-anything with two fixes of our own, the workspace, the port rules in `rust/RULES.md`, the CI jobs, and the first unit, `core-i18n`, which holds the one message catalog of both binaries. Its units are `core-i18n`, `sim-data`, `sim-cfgfile` and `sim-frames`. The simulator's device and webs are native code in `airos-tui-sim`, and the `airos-tui` package builds the `airos-tui-simulator` binary ([E01's design](arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md), [contract.yaml](arch-epic-simulator-in-rust/contract.yaml)).

## Outcome

Anyone trying the program (UJ-5), and every later epic's tests, run `airos-tui-simulator` without Python, and it answers as the Python simulator does.

## OKRs

No key result of O1 moves here. The simulator is the bench on which `bench.py` measures Memory and Live CPU from E03 on.

## Invariants

Every epic inherits the initiative's invariants ([initiative](../../initiative-rust-port.md#invariants)).

- **INV-1 — Same behavior toward the antenna:** The Rust version shall send each antenna the requests, keys and values the Python version sends, on airOS 8 and on airOS 6 over HTTP.
- **INV-2 — Done at the gate:** IF `rust-anything gate` has not passed on a unit, THEN the builder shall not mark that unit done.
- **INV-3 — No traffic to real devices:** IF the maintainer has not authorized it for the current task, THEN the agent shall not send traffic to a real device or network.
- **INV-4 — No secrets in files:**
  - Contributors and agents shall keep passwords, keys and other secrets out of the code, fixtures, documents and logs.
  - The Rust version shall create its backups, `debug.log` and `recent.json` readable only by their user.
- **INV-5 — Same data folder:** The Rust version shall read and write the files of `~/.local/share/airos-tui/` (or `$XDG_DATA_HOME/airos-tui/`) in the Python version's formats.
- **INV-6 — Nothing else to install:** The `airos-tui` executable shall run with no Python interpreter, `dialog` or `whiptail` on the host.
- **INV-7 — What the compiler checks:**
  - The released Rust code shall contain no `unsafe`.
  - The released Rust code shall pass `cargo clippy -- -D warnings`.
- **INV-8 — Nothing leaves the user's networks unasked:** IF the user has not asked for a firmware check, download or release notes, THEN the Rust version shall send nothing beyond the user's networks.
- **INV-9 — Two languages:** The Rust version shall show every user-facing text in the language the user chose, English or Spanish.

## Requirements

The version (AD-7):

- **E01-REQ-01 — Version in core:** The repository shall define `__version__` only in `airos_tui/core/version.py`.
- **E01-REQ-02 — Re-export:** `airos_tui/__init__.py` shall re-export `__version__` from `airos_tui/core/version.py`.
- **E01-REQ-03 — Release tooling follows:** `pyproject.toml`'s version path and AGENTS.md's release line shall name `airos_tui/core/version.py`.
- **E01-REQ-04 — No false cycle:** WHEN `__version__` has moved, `rust-anything analyze` with AGENTS.md's excludes shall show no import cycle through the package root.

rust-anything with our fixes (AD-21):

- **E01-REQ-05 — Patched install:** The uConsole and CI shall install rust-anything from tag `v5.3.1` with the patches in `rust/patches/rust-anything-5.3.1/`. (Replaced by E01-REQ-67 when story 16 lands.)
- **E01-REQ-06 — Gated dependency left out:** WHEN a unit imports a gated unit, the patched `gate` shall leave that dependency out of the unit's `size` check.
- **E01-REQ-07 — Trailing underscore:** WHEN an export's name ends in `_`, the patched `bridge` shall generate bindings that pass clippy with `-D warnings`.
- **E01-REQ-08 — A test per fix:** Each patch shall carry a test that fails without the patch and passes with it. (Retired with the patches by E01-REQ-67.)
- **E01-REQ-09 — Independent review:** A fresh agent shall review each patch before its commit.
- **E01-REQ-10 — Upstream only with a yes:** IF the maintainer has not approved the upstream issue and pull request, THEN no agent shall send them.
- **E01-REQ-11 — Report the bridge too:** The upstream report shall also name the bridge's missed write of `sim_hash` to `SIM_PASSWORDS`.

The workspace and CI (AD-23, AD-32):

- **E01-REQ-12 — Workspace:** The `rust/` workspace shall follow the spine's structural seed, with its toolchain pinned in `rust/rust-toolchain.toml`.
- **E01-REQ-13 — Port rules:** `rust/RULES.md` shall hold the spine's consistency conventions, added with `rust-anything rules --add`.
- **E01-REQ-14 — Two architectures:** CI's `rust` job shall run on `ubuntu-24.04` and `ubuntu-24.04-arm` for each push and pull request.
- **E01-REQ-15 — Lints:** CI's `rust` job shall run the spine's Lints convention on the workspace and on every unit (INV-7).
- **E01-REQ-16 — Tests:** CI's `rust` job shall run `cargo test` on the workspace and on every unit.
- **E01-REQ-17 — Map:** CI's `rust` job shall run `rust-anything map --check`.
- **E01-REQ-18 — No enable committed:** IF `git grep ">>> rust-anything:"` finds a block in `airos_tui/` or `airos_simulator/`, THEN CI shall fail.
- **E01-REQ-19 — Diff in CI:** WHEN a unit of this epic lands, CI's `rust` job shall run `rust-anything diff` on it.

The units (AD-24 to AD-26):

- **E01-REQ-20 — Gated units:** Each of `core-i18n`, `sim-data`, `sim-cfgfile` and `sim-frames` shall pass `rust-anything gate` locally, recorded in `rust/audit.jsonl` (INV-2).
- **E01-REQ-21 — Size budget:** IF a unit's port exceeds its `size` budget, THEN the builder shall stop and ask the maintainer for a `[[size]]` decision (AD-4).
- **E01-REQ-22 — Catalog API:** `airos-tui-core-i18n` shall expose `tr`, `n_`, `current_language`, `set_language` and `detect_language` with C6's behavior.
- **E01-REQ-23 — Msgid without Spanish:** IF the Rust code passes `tr(` or `n_(` a literal with no entry in `core-i18n`'s `es.json`, THEN the catalog test shall fail.
- **E01-REQ-24 — Catalogs in step:** IF a key of `airos_tui/locales/es.json` is missing from the Rust catalog or differs there, THEN the catalog test shall fail.
- **E01-REQ-25 — airView fingerprints:** For about 60 frame, frequency and width combinations, a `cargo test` shall match `airview_payload`'s sha256 with the Python's (AD-26).
- **E01-REQ-26 — No Python, no pass:** IF `python3` is missing, THEN the fingerprint test shall fail.

The simulator (AD-22, AD-30; C1, C2):

- **E01-REQ-27 — Second binary:** The `airos-tui` package shall build `airos-tui-simulator` behind its default `simulator` feature (AD-19).
- **E01-REQ-28 — Command line:** `airos-tui-simulator` shall accept each flag of C1 with the Python simulator's name, type, default, choices and checks.
- **E01-REQ-29 — Bad command line:** IF its command line is invalid, THEN `airos-tui-simulator` shall exit with code 2 and argparse's usage and error lines, translated.
- **E01-REQ-30 — Order of checks:** WHEN a client connects, `airos-tui-simulator` shall handle the request in the Python simulator's order of checks.
- **E01-REQ-31 — airOS 8 base:** `airos-tui-simulator` shall serve airOS 8's login, status, configuration reads and writes, test mode and restarts as the Python simulator does.
- **E01-REQ-32 — airOS 8 whole:** `airos-tui-simulator` shall serve every other airOS 8 path, mode and action that the Python simulator serves.
- **E01-REQ-33 — airOS 6:** `airos-tui-simulator` shall serve every airOS 6 path, mode and action that the Python simulator serves.
- **E01-REQ-34 — Discovery:** WHEN started with `--discovery PORT`, `airos-tui-simulator` shall answer Ubiquiti discovery on 127.0.0.1:PORT as the Python simulator does.
- **E01-REQ-35 — Announcements:** WHEN started with `--announce IFACE`, `airos-tui-simulator` shall send its CDP and LLDP frames through a `pnet_datalink` channel (AD-30).
- **E01-REQ-36 — Announce without privilege:** IF `--announce` lacks root or `CAP_NET_RAW`, THEN `airos-tui-simulator` shall exit with code 2 and C1's message.
- **E01-REQ-37 — Journal:** WHEN started with `--journal FILE`, `airos-tui-simulator` shall write one C2 line per HTTP request or UDP datagram, control requests excepted.
- **E01-REQ-38 — Journal kept private:** `airos-tui-simulator` shall create its journal file with mode 0600 (INV-4).

Repeatable sessions and the recording (AD-27, AD-28; C5):

- **E01-REQ-39 — Seeded tokens:** WHEN started with `--seed N`, each simulator shall draw every session id and token as C5 defines.
- **E01-REQ-40 — Seed outside the units:** The Python simulator shall hold `--seed` outside its unit modules, so recordings of the units stay valid.
- **E01-REQ-41 — Replay at 100 %:** `airos-tui-simulator` shall pass `app replay` of the airOS 8 recording made by `app record --http` on the Python simulator, at 100 %.
- **E01-REQ-42 — Replay in CI:** CI's `rust` job shall run `app replay` against the debug `airos-tui-simulator`.

The suites against the Rust simulator (AD-29; C3, C4):

- **E01-REQ-43 — Control API:** WHEN started with `--control`, `airos-tui-simulator` shall answer C3's endpoints under `/__sim/`.
- **E01-REQ-44 — Control lifetime:** WHEN started with `--control` and its standard input reaches end of file, `airos-tui-simulator` shall exit.
- **E01-REQ-45 — Suites on Rust:** WHEN `AIROS_SIM=rust`, every suite and every e2e scenario shall pass, except the seven `PYTHON_SIM_ONLY` cases.
- **E01-REQ-46 — Python-only cases:** Each `PYTHON_SIM_ONLY` case shall still pass against the Python simulator.
- **E01-REQ-47 — bench.py:** `bench.py` shall read `AIROS_SIM` and `AIROS_SIM_BIN`, keeping the Python simulator as its default.
- **E01-REQ-48 — Suites in CI:** CI's `suites-rust-sim` job shall run the suites and the e2e scenarios with `AIROS_SIM=rust` on x86_64.
- **E01-REQ-49 — Process switch:** WHEN `AIROS_SIM=rust`, `tests/_common.py` shall give the e2e scenarios `SIM_CMD` as the binary that `AIROS_SIM_BIN` names.

The closing stories ([retrospective](epic-simulator-in-rust-retrospective.md), actions 1 to 5, and 9):

- **E01-REQ-50 — Journal in order:** WHEN a client sends a request after it has read the previous answer, `airos-tui-simulator` shall journal both in that order.
- **E01-REQ-51 — Journal kept:** IF `airos-tui-simulator` cannot start, THEN it shall leave an existing journal file unchanged.
- **E01-REQ-52 — Causes in the journal:** `airos-tui-simulator` shall write in each unanswered HTTP entry why it gave no answer, as C2 defines.
- **E01-REQ-53 — Multipart as the Python's:** `airos-tui-simulator` shall read a multipart body's names, file names and boundary as the Python simulator does.
- **E01-REQ-54 — Shared passwords:** WHEN the shared password file gives a hash two passwords, `airos-tui-simulator` shall use the last one.
- **E01-REQ-55 — Control values:** IF a control request gives a field a value that the device cannot hold, THEN `airos-tui-simulator` shall answer 400.
- **E01-REQ-56 — Random comparison:** IF the two simulators answer the same random request sequence differently, THEN CI's `rust` job shall fail.
- **E01-REQ-57 — Values compared:** `airos-tui-sim`'s tests shall compare the power, the local time, the byte counters and the command line's defaults with the Python simulator's.
- **E01-REQ-58 — The simulator named:** `tests/run.py` shall print the simulator it runs against and the number of cases it skipped.
- **E01-REQ-59 — Wrong simulator:** IF `AIROS_SIM=rust` and a suite runs the Python simulator's `make_server` or `main` outside `PYTHON_SIM_ONLY`, THEN CI shall fail.
- **E01-REQ-60 — A shim that refuses:** IF a suite changes a value that cannot reach the binary, THEN `tests/sim_rust.py` shall raise an error.
- **E01-REQ-61 — No tight limits:** `airos-tui-sim`'s tests shall give each request at least 5 seconds to arrive.
- **E01-REQ-62 — Same behavior:** Story 15's builder shall change no answer, journal line or recorded case of `airos-tui-simulator`.
- **E01-REQ-63 — One copy:** `airos-tui-sim` shall define each helper once.
- **E01-REQ-64 — No cycles:** The modules of `airos-tui-sim` shall import each other without a cycle.
- **E01-REQ-65 — File size:** Except for `http.rs` and `argparse.rs`, no file under `airos-tui-sim`'s `src/` shall exceed 900 lines.
- **E01-REQ-66 — Messages of their own:** IF an announcement or the password file fails, THEN the message shall name what failed.
- **E01-REQ-67 — Released tool:** The uConsole and CI shall install rust-anything from tag `v6.1.0` with no patch.
- **E01-REQ-68 — Gated again:** Each of the four units shall pass `gate` of rust-anything 6.1.0 after every unit it depends on (INV-2).
- **E01-REQ-69 — CI on the release:** CI's `rust` job shall run `diff`, `app replay` and `map --check` with rust-anything 6.1.0.
- **E01-REQ-70 — Names, not lines:** The hand-written comments of `airos-tui-sim` and the four units shall name the Python function they mirror, not its line.
- **E01-REQ-71 — Pages reached:** IF a random comparison as long as CI's gets no 200 for a page of either airOS version, THEN `tests/compare_sims.py` shall fail.
- **E01-REQ-72 — Panics seen:** IF `airos-tui-simulator` panics during a random comparison, THEN `tests/compare_sims.py` shall count a difference.
- **E01-REQ-73 — The binary compared:** `tests/compare_sims.py` shall print the Rust binary that it compares and when it was built.
- **E01-REQ-74 — Tolerances tested:** The battery shall test that each tolerance of the random comparison passes what it allows and fails what it does not.
- **E01-REQ-75 — A FAIL is a failure:** IF a suite or an e2e group prints a `FAIL`, THEN `tests/run.py` shall fail, whatever that suite's exit code.
- **E01-REQ-76 — An old binary:** IF `AIROS_SIM=rust` and the binary is older than a source it is built from, THEN `tests/run.py` shall exit with an error before the first suite.
- **E01-REQ-77 — Nothing checked:** IF a suite or an e2e group checks nothing, THEN `tests/run.py` shall fail, unless it is a QEMU suite that skips itself.
- **E01-REQ-78 — One line splitter:** `airos-tui-sim` shall split text and bytes into lines with one function.
- **E01-REQ-79 — The journal's missing tests:** `airos-tui-sim`'s tests shall check the journal with unanswered requests, with a refused `--announce` and when it cannot be emptied.

## Story Coverage Matrix

| Story | Chunky Vertical Slice | Requirements Covered | Binding Invariants | OKRs Moved |
| --- | --- | --- | --- | --- |
| **1** | The airos-tui version lives in core | E01-REQ-01, E01-REQ-02, E01-REQ-03, E01-REQ-04 | INV-1 | — |
| **2** | rust-anything is patched and the Rust workspace passes CI | E01-REQ-05 to E01-REQ-18 | INV-2, INV-3, INV-7 | — |
| **3** | core-i18n passes gate and serves the catalog | E01-REQ-07, E01-REQ-19, E01-REQ-20, E01-REQ-21, E01-REQ-22, E01-REQ-23, E01-REQ-24 | INV-2, INV-7, INV-9 | — |
| **4** | sim-data passes gate, airView proved by fingerprints | E01-REQ-06, E01-REQ-19, E01-REQ-20, E01-REQ-21, E01-REQ-25, E01-REQ-26 | INV-2, INV-7 | — |
| **5** | sim-cfgfile and sim-frames pass gate on top of sim-data | E01-REQ-06, E01-REQ-19, E01-REQ-20, E01-REQ-21 | INV-2, INV-7 | — |
| **6** | airos-tui-simulator serves airOS 8 login, configuration and test mode | E01-REQ-27 to E01-REQ-31, E01-REQ-37, E01-REQ-38, E01-REQ-49 | INV-1, INV-2, INV-3, INV-4, INV-7, INV-9 | — |
| **7** | airos-tui-simulator serves airOS 8 maintenance | E01-REQ-28, E01-REQ-32 | INV-3, INV-7 | — |
| **8** | airos-tui-simulator serves airOS 8 live and network pages | E01-REQ-28, E01-REQ-32 | INV-3, INV-7 | — |
| **9** | airos-tui-simulator serves airOS 6 | E01-REQ-28, E01-REQ-33 | INV-7 | — |
| **10** | airos-tui-simulator answers discovery and sends CDP and LLDP | E01-REQ-28, E01-REQ-34 to E01-REQ-37 | INV-3, INV-7, INV-9 | — |
| **11** | Seeded sessions make the airOS 8 recording replay at 100 % | E01-REQ-28, E01-REQ-39 to E01-REQ-42 | INV-1, INV-4, INV-7 | — |
| **12** | The suites pass against the Rust simulator | E01-REQ-28, E01-REQ-37, E01-REQ-43 to E01-REQ-48 | INV-1, INV-3, INV-4, INV-7 | — |
| **13** | The journal tells what happened, in order | E01-REQ-37, E01-REQ-50 to E01-REQ-55 | INV-1, INV-4, INV-7 | — |
| **14** | A difference between the two simulators fails CI | E01-REQ-56, E01-REQ-57, E01-REQ-61 | INV-1, INV-3, INV-4, INV-7 | — |
| **17** | A battery says which simulator it proved | E01-REQ-58 to E01-REQ-60 | INV-1 | — |
| **15** | The Rust simulator keeps one copy of each thing | E01-REQ-62 to E01-REQ-66, E01-REQ-70 | INV-1, INV-2, INV-7, INV-9 | — |
| **16** | The four units pass gate on rust-anything 6.1.0 | E01-REQ-19, E01-REQ-20, E01-REQ-67 to E01-REQ-70 | INV-2, INV-7 | — |
| **18** | The tests fail when they prove nothing | E01-REQ-71 to E01-REQ-79 | INV-1, INV-3, INV-4, INV-7 | — |

## Done when

- `__version__` lives in `airos_tui/core/version.py`, `airos_tui/__init__.py` re-exports it, `pyproject.toml` and AGENTS.md's release line point to it, and `analyze` runs again with AGENTS.md's excludes (AD-7).
- `core-i18n`, `sim-data`, `sim-cfgfile` and `sim-frames` pass `rust-anything gate` against the Python version, with rust-anything as E01-REQ-67 says (INV-2).
- `airos-tui-simulator`, built from the `airos-tui` package with its `simulator` feature, answers `app replay` of an `app record --http` of the Python simulator at 100 %, and writes the request journal with `--journal` (AD-6, AD-12, AD-19, AD-28).
- Every suite and every e2e scenario passes with `AIROS_SIM=rust`, except the seven `PYTHON_SIM_ONLY` cases, and those seven still pass against the Python simulator (AD-29).
- CI's `rust` job runs on x86_64 and aarch64 the Lints convention on the workspace and every unit, `cargo test`, `map --check`, `diff` on every unit, `app replay` and AD-23's check; its `suites-rust-sim` job runs the suites with `AIROS_SIM=rust`; `rust/RULES.md` holds the spine's conventions (INV-7).
- The Rust catalog test fails on a msgid that the code uses with no Spanish entry (AD-17, INV-9).
- The journal lists the requests of one client in the order it sent them, with the four cores busy too, and CI fails when the two simulators answer a random sequence differently (stories 13 and 14).
- A battery names the simulator it ran against, and a suite on the wrong one fails (story 17).
- `airos-tui-sim` holds each helper once, with no module cycle and no file under `src/` over 900 lines but `http.rs` and `argparse.rs`, and every recording passes as before (story 15).
- The four units pass `gate` on the released rust-anything 6.1.0, with no patch of ours (story 16).
- The random comparison fails when it misses a page or the Rust simulator panics, and a battery fails on a `FAIL`, on an old binary and on a suite that checks nothing (story 18).

## Boundaries

- Non-goal: the `airos-tui` binary's own command line, `--version` and `--discover` (E02).
- Non-goal: the `core/` units other than `core-i18n`, and every `device/` unit (E02, E03, E05).
- Non-goal: a front door, `app wire` or `app lift` for the simulator (AD-6).
- Non-goal: `enable` and `shadow`; this epic uses neither, and no `enable` block reaches a commit (AD-23).
- Non-goal: HTTPS in the Rust simulator, and receiving CDP and LLDP (E02 decides both).
- Non-goal: `bench.py` on the Rust simulator by default (E03 decides).
- The simulator's `device.py`, `web8.py`, `web6.py`, `server.py`, `cli.py` and `i18n.py` become native code in `airos-tui-sim`, which calls `airos-tui-core-i18n` (AD-19, AD-22).
- Touch point: `airos_tui/__init__.py`, `pyproject.toml` and AGENTS.md — AD-7's move of `__version__`; owner: this epic.
- Touch point: `airos_tui/locales/es.json` — seeds the catalog that `core-i18n` embeds (AD-17); owner: this epic.
- Touch point: `airos_simulator/` — the Python simulator stays the reference for gate and `app record --http` until E09, and gains `--seed` (AD-27); owner: this epic.
- Touch point: `tests/_common.py`, `tests/run.py`, `tests/sim_rust.py`, `tests/sim-cases/` and `tests/bench/bench.py` — the suites' switch, the shim, the recording's inputs and `bench.py`'s variables (C4); owner: this epic.
- Touch point: `.github/workflows/tests.yml` — gets the `rust` and `suites-rust-sim` jobs; owner: this epic.
- Touch point: rust-anything upstream — the issue and pull request for AD-21's fixes, sent only with the maintainer's yes.
- Touch point: `airos-tui-simulator`, its `--journal`, the control API, the workspace and `rust/RULES.md` — consumed by every later epic, first epic-binary-and-discovery.

## References

- parent — _bmad-output/initiative-rust-port/initiative-rust-port.md, sections Capabilities, Invariants
- prd — _bmad-output/initiative-rust-port/prd-rust-port/prd-rust-port.md, section Epic map, E01
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections Capability map, Consistency conventions, Contract index (AD-1 to AD-9, AD-12, AD-16, AD-17, AD-19)
- architecture — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md, sections Story seam contracts, Component and state flows, Invariants and decisions (AD-21 to AD-32)
- contract — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml (C1 to C5)
- retrospective — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/epic-simulator-in-rust-retrospective.md, sections Findings, Action items
- project rules — AGENTS.md

## Notes

- Decision: 2026-12-13 — The first change of this epic moves `__version__` to `airos_tui/core/version.py`, before any `bridge` and before `analyze` runs again (AD-7).
- Decision: 2026-12-13 — E01's `arch-epic` settled every open question of this epic (its table "The epic's open questions, settled here"): a unit on top of a gated unit works with AD-21's patches; `sim-data`'s `size` is about 810 of 1,427 lines; `record --sandbox` works on the uConsole with bubblewrap; `enable` and `shadow` follow AD-23.
- Decision: 2026-12-13 — Also settled there: the suites reach the Rust simulator through AD-29 (C3, C4); `device.py`, `web8.py` and `web6.py` are native (AD-22); the command line, the deterministic mode, the journal and the recording are C1, C2, C5, AD-27 and AD-28.
- Decision: 2026-12-13 — Also settled there: the msgids and the embedded `es.json` pass `literals` and `size` with no mark; CI follows AD-32; raw frames go through `pnet_datalink` (AD-30); local time uses jiff (AD-31).
- Decision: 2026-12-13 — "The Python suites pass" reads as AD-29 defines it, e2e scenarios included; this replaces the earlier assumption.
- Decision: 2026-12-13 — No `prd-epic`: what the simulator does is what the Python simulator does, proved by `gate`, `app replay` and the suites. No UX design: the simulator has no screens.
- Decision: 2026-12-13 — The stories follow the arch-epic's build order. Step 4 became stories 4 and 5, so story 5 proves the size patch a second time; step 5 became stories 6 to 10, each verifiable in one sitting.
- Decision: 2026-12-13 — Stories 1 and 2 do not wait on each other: they touch no common file. Table order keeps AD-21's "right after AD-7".
- Decision: 2026-12-13 — Stories 6 to 12 share `airos-tui-sim`, so they form one lane, each after the one before.
- Decision: 2026-12-13 — Story 6 accepts every flag of C1 but `--seed`, which story 11 adds to both simulators, so the usage line, the help and the errors are checked once; `--mgmt-ip`, `--web-follow` and `--dhcp-ip` work from story 6, and stories 7 to 12 give the other flags their effect. The maintainer left this call to the PO.
- Decision: 2026-12-13 — The process half of C4 (`AIROS_SIM_BIN` to `SIM_CMD`, which the e2e scenarios start) moves from build step 7 to story 6, so stories 6 to 10 each bring their e2e scenarios to green; story 12 keeps the control API, the shim, `bench.py`, `test_neighbors_netns.py` and the CI job. The contract does not change. The maintainer left this call to the PO.
- Decision: 2026-12-13 — A message that only the Rust code uses (the help of `--journal`, `--control`, `--bind`, `--sim-passwords`) goes only in `core-i18n`'s `es.json`, because `tests/test_i18n.py` fails on Python entries no code uses; E01-REQ-24 checks one direction only. Any story that changes `core-i18n`'s `es.json` runs its gate again locally (INV-2). The maintainer left this call to the PO.
- Decision: 2026-12-15 — The open question on AD-21's fixes is settled: upstream merged both (#2357, #2358), and rust-anything 6.1.0, published on 2026-12-14, carries them. Story 16 moves to it.
- Decision: 2026-12-15 — The maintainer accepted the epic with open items (retrospective) and asked for closing stories: 13, 14, 17 and 15 for the retrospective's actions 1 to 4, and 16 for action 5, in that order. 14 comes before 15 because it is the net under it; 17 touches only `tests/` and waits for nobody. The twelve finished stories stay as they are.
- Decision: 2026-12-15 — The retrospective's action 4 is split between stories 13 (what the simulator reads and shares) and 17 (what a battery proves), where each half can be verified end to end.
- Decision: 2026-12-15 — Outside these stories: the architecture's corrections (but for the convention that E01-REQ-68.2 adds to the spine) and `core-config`'s budget (action 6, Winston with E02's design) and the working rules (action 7, the maintainer).
- Decision: 2026-12-16 — The maintainer accepted the epic again with open items (retrospective, second pass) and asked for one more closing story, 18, for its action 9, before E02's first story: every later epic leans on these tests. The seventeen finished stories stay as they are.
- Decision: 2026-12-16 — Story 18 takes from finding F35 the tests that cost a row or a short test (the order of unanswered requests, the journal after a refused `--announce`, the one that cannot be emptied). The late run (`AIROS_SIM_TEST_LATE`, about 36 minutes on the uConsole) stays by hand, when the crate's tests change.
