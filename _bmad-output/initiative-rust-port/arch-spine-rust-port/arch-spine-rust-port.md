---
title: "airos-tui in Rust: architecture spine"
template: arch-spine
version: 1.4.0
status: final
created: "2026-12-12"
updated: "2026-12-20"
sources: [_bmad-output/initiative-rust-port/prd-rust-port/prd-rust-port.md, _bmad-output/initiative-rust-port/brief-rust-port/brief-rust-port.md, _bmad-output/initiative-rust-port/research/rust-anything-analyze.md, _bmad-output/initiative-rust-port/initiative-rust-port.md, AGENTS.md, docs/design.md, .wiki/pages/sintesis/port-rust.md, airos_tui/device/client.py, airos_tui/core/debuglog.py, tests/emu/emu6.py, tests/emu/emu8.py, tests/_common.py]
---

# airos-tui in Rust: architecture spine

## Table of Contents

- [Context and inherited invariants](#context-and-inherited-invariants): PRD, OKR bounds, INV-1 to INV-9, what was verified for this spine
- [Coupling radar](#coupling-radar): cross-epic signals: bench, simulator, Session, catalog, Data folder
- [Design paradigm and boundaries](#design-paradigm-and-boundaries): layers, crates, dependency direction, ownership
- [Invariants and decisions](#invariants-and-decisions): AD-1 to AD-20; units (OQ-4), HTTPS (OQ-5), interface (OQ-2)
- [Consistency conventions](#consistency-conventions): naming, Python semantics, errors, messages, lints, tests, `RULES.md`
- [Stack](#stack): verified versions
- [Structural seed and operations](#structural-seed-and-operations): workspace layout, unit life cycle, CI, releases, entities
- [Contract index](#contract-index): cross-epic contracts and their owners
- [Capability map](#capability-map): epics, crates, the units each epic ports
- [Explicitly deferred decisions](#explicitly-deferred-decisions): what each epic's `arch-epic` settles
- [Open questions](#open-questions): OQ-9, TLS on older airOS 8 releases; OQ-8, answered

## Context and inherited invariants

This spine is the build substrate of [initiative-rust-port](../initiative-rust-port.md). It builds on the [PRD](../prd-rust-port/prd-rust-port.md) (final), the [brief](../brief-rust-port/brief-rust-port.md) and [rust-anything's analysis](../research/rust-anything-analyze.md). It settles the PRD's three questions for the architect: how the units are cut (OQ-4), the HTTPS stack (OQ-5) and the interface library (OQ-2). No parent `arch-enterprise` exists.

**Settled by the PRD, not reopened:** E01 (the simulator) first; airOS 6 over plain HTTP only, which the maintainer reopened on 2026-12-20 (amended in 1.4.0: [E03's AD-59](../tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md#ad-59--an-airos-6-over-https-is-an-antenna-like-any-other) opens an airOS 6 over HTTPS where rustls can, tried on 6.3.26, and the PRD follows); the simulator as a second binary, `airos-tui-simulator`; one executable without Python or `dialog`; no `unsafe` in what ships (the temporary PyO3 bridge excluded); Linux on aarch64 and x86_64; the key results below.

**Key results** ([OKRs](../prd-rust-port/prd-rust-port.md#okrs), measured by [bench.py](../../../tests/bench/bench.py) on the uConsole):

| Key result | Passable | Good | Decisions that carry it | Expected `[ASSUMPTION: estimates, first measured at E02 and E03]` |
|---|---|---|---|---|
| Start (OKR-1): `airos-tui --version`, median of 20 | < 50 ms | < 20 ms | AD-10, AD-16, AD-20 | under 10 ms: a static binary, no runtime to start, no catalog read for `--version` |
| Memory (OKR-2): peak resident memory in the session | ≤ 15 MB | ≤ 8 MB | AD-3, AD-10, AD-15 | 4 to 7 MB: system allocator, no executor, two screen buffers |
| Live CPU (OKR-3): airView windows, as a share of the Python's | ≤ 50 % | ≤ 20 % | AD-10, AD-13, AD-15 | under 10 %: one request and one partial redraw per refresh |
| Size (OKR-4): stripped aarch64 `airos-tui` | ≤ 15 MB | ≤ 8 MB | AD-3, AD-13, AD-14, AD-15, AD-16, AD-18, AD-20 | 6 to 8 MB: ring, ratatui, regex, the catalog, unwind tables, LTO and `opt-level = "s"` |

**Invariants** ([INV-1 to INV-9](../prd-rust-port/prd-rust-port.md#invariants)), and the decisions that hold each:

| Invariant | Held by |
|---|---|
| Same behavior toward the antenna (INV-1) | AD-5, AD-9, AD-11, AD-12, AD-14 |
| Done at the gate (INV-2) | AD-1, AD-2: no gate check is loosened by plan. Only the maintainer can sign a `size` over its budget (AD-4), and none is signed |
| No traffic to real devices (INV-3) | AD-8; tests on 127.0.0.x (conventions) |
| No secrets in files (INV-4) | AD-8, AD-18; conventions "Logging and secrets", "Data folder" |
| Same data folder (INV-5) | Convention "Data folder" |
| Nothing else to install (INV-6) | AD-3, AD-6, AD-13, AD-20 |
| What the compiler checks (INV-7) | AD-3; convention "Lints", for product and unit crates |
| Nothing leaves the user's networks unasked (INV-8) | AD-14 |
| Two languages (INV-9) | AD-5, AD-16, AD-17 |

**Shared nouns**, used verbatim: Antenna, Discovered device, Session, Device configuration, Pending changes, Test mode, Limits, Backup, Data folder, Message catalog, Simulator, Unit ([PRD](../prd-rust-port/prd-rust-port.md#shared-nouns-and-seams)).

**Ratified from the Python code:**

- Layers `core/` → `device/` → `screens/` → `cli.py`; a layer imports only earlier ones ([AGENTS.md](../../../AGENTS.md)). The one breach went with AD-7: `device/client.py` and `device/firmware.py` imported `__version__` from the package root, which holds `cli.py`; now they take it from `core/version.py`.
- The device's page models in `device/` are functions over `Config` with no I/O. Only `client.py` (HTTP), `discovery.py` (sockets) and `firmware.py` (Ubiquiti's servers) do network I/O; `core/debuglog.py` writes `debug.log`.
- The antenna client opens one connection per request, sends `Connection: close`, keeps its own cookies and follows no redirect ([client.py](../../../airos_tui/device/client.py)).
- Texts are English msgids through `tr()` and `N_()`, translated by `locales/es.json` (1,815 entries on 2026-12-17); the simulator uses the same catalog.
- The Python opens its private files with mode 0600 and then sets 0600 again with `fchmod`; it creates the Data folder and the backups folder with mode 0700 ([debuglog.py](../../../airos_tui/core/debuglog.py)).
- Tests are scripts on 127.0.0.x. 22 suites run the simulator in-process and read its device state; the e2e scenarios and `bench.py` start it as a process ([tests/_common.py](../../../tests/_common.py)).

**Verified for this spine (2026-12-12, on a scratch copy of the repository, nothing committed):**

- `rust-anything bridge` takes one Python file as a unit (`airos_tui/device/radio.py`, `airos_simulator/cfgfile.py`).
- A unit crate that only delegated to a plain crate passed `behavior` (622/622) and `held-out`, and failed `size`. Gate counts every file of a plain path dependency: the port measured 5.6 times the original's lines, and 14.2 times after the probe added an unused module to the plain crate. Gate leaves a gated unit crate out of a dependent's `size`.
- A binary on a unit crate with `default-features = false` runs, with no libpython in `ldd`.
- pyo3 0.30 with abi3 needs no Python interpreter to build on Linux: `pyo3-build-config` 0.30.1 falls back to the stable ABI (read in its source, not yet run on a host without Python).
- The tests record a `Config` as `{"$object": "Config", "attrs": {"_d": {...}}}`. Such a recording holds wrong answers: the original is given a `dict` with those two keys (E02's design, 2026-12-17; its AD-36 says how to record one).
- airOS 8.7.25's web (emu8's root file system) is lighttpd 1.4.54 with OpenSSL 1.1.1t: it offers TLS 1.3 and TLS 1.2 with ECDHE and AES-GCM.

## Coupling radar

The PRD saves one note for an epic: E03 adds to `bench.py` the steps through the new interface's live screens. The cross-cutting signals from that note and the shared nouns:

| Signal | Epics | Settled in |
|---|---|---|
| `bench.py` and the e2e scenarios drive the TUI with tmux keys and wait for screen text | E03, E09 | AD-15; convention "Screen markers" |
| The simulator is every epic's bench; its journal proves INV-1 for requests | E01, then E02 to E09 | AD-12, AD-19 |
| One antenna client and one Session for every screen and thread | E02 to E08 | AD-11, AD-14; "Ownership" below |
| Pending changes and Test mode cross every settings epic | E04 to E08 | AD-11; E04's `arch-epic` |
| One message catalog for two binaries | All | AD-17 |
| One owner of the Data folder's files and their modes | E02, E04, E08 | Convention "Data folder" |
| Python-semantics helpers that every unit needs | E01 to E08 | AD-4 |
| One error type for the antenna's errors | E02 to E08 | Convention "Errors" |

## Design paradigm and boundaries

**Paradigm:** a layered modular monolith in one Cargo workspace, with two binaries and synchronous code on std threads (AD-10). It keeps the Python's layers and adds one, the flows: the UI-free sequences of requests that today live inside `screens/` and `cli.py` (AD-11).

| Layer | Crates | Owns | Python origin |
|---|---|---|---|
| Units | `rust/units/<package>-<module>/`, one per Python module (AD-1) | The ported logic: `tr()`, `Config`, validation, page models, parsers, the simulator's data | Modules of `core/`, `device/`, `airos_simulator/` |
| I/O edges | `airos-tui-io` | The antenna HTTP client and TLS, discovery's sockets, the Ubiquiti client, the debug log file, the Data folder, the error type | `client.py`'s `AirOS`, `discovery.py`'s sockets, `firmware.py`'s downloads, `debuglog.py`'s `start_debug` and `stop_debug`, `cli.py`'s recent devices, `core/errors.py` |
| Flows | `airos-tui-flows` | The Session; connect and log in, first setup, safe write, Test mode, following the antenna, backups, firmware update | `screens/apply.py` and the action methods of `screens/`, `cli.py` |
| Interface | `airos-tui` (library and both binaries) | Screens, widgets, command lines, entry points | `screens/`, `cli.py`, redesigned |
| Simulator runtime | `airos-tui-sim` | HTTP server, discovery responder, announcements, journal, command line; the device state and the webs, native too (E01's AD-22) | `server.py`, `cli.py`, `device.py`, `web8.py`, `web6.py` |

```mermaid
flowchart BT
  subgraph units["rust/units: rust-anything crates"]
    I18N["core-i18n: tr()"]
    CORE["core-config, core-validation, core-debuglog"]
    DEV["device-* units"]
    SIMU["sim-* units"]
  end
  CORE --> I18N
  DEV --> CORE
  SIMU --> I18N
  CAT["airos-tui-catalog: es.json, from E02"]
  IO[airos-tui-io] --> DEV
  FL[airos-tui-flows] --> IO
  TUI["airos-tui: TUI, CLI, bins"] --> FL
  SIM[airos-tui-sim] --> SIMU
  TUI -->|"optional, feature simulator"| SIM
  TUI --> CAT
  SIM --> CAT
  FL -.->|dev-dependency: tests| SIM
```

Arrows point from a crate to what it uses. Every arrow into a unit crate sets `default-features = false` (AD-3).

**Ownership:**

- The Antenna owns its Device configuration and Test mode.
- `airos-tui-io`'s `AirOS` client holds the cookies and the CSRF token, as the Python's does.
- `airos-tui-flows` holds the Session (one `AirOS` client, the login state, the Antenna's identity) and Pending changes, in memory.
- `airos-tui-io` alone reads and writes the Data folder.
- Authentication is the antenna web's own login. airos-tui keeps no accounts and has no tenancy.

**Telemetry hooks** for the key results: `bench.py` measures the process from outside (start, peak resident memory, CPU). The binaries add no telemetry, and nothing leaves the user's networks (INV-8).

## Invariants and decisions

The architect checked each decision against the Passable and Good bounds of OKR-1 to OKR-4 and against INV-1 to INV-9 (tables in [Context](#context-and-inherited-invariants)). AD-1 to AD-9 answer OQ-4, AD-13 and AD-14 answer OQ-5, and AD-15 answers OQ-2.

### AD-1 — One Python module, one unit
- **Binds:** E01 to E08
- **Prevents:** one 16,909-line unit that cannot pass gate before E08, and two agents editing one crate.
- **Rule:** Each module with recordable exports is bridged alone: `rust-anything bridge . <file> --name airos-tui-<package>-<module> -o rust/units/<package>-<module> --end-state scaffold`.
- **Rule:** The units of `airos_tui/` are the modules of `core/` and `device/`, except `core/errors.py` and `core/version.py` (AD-7). The error classes become a Rust type in `airos-tui-io`.
- **Rule:** The units of `airos_simulator/` are `cfgfile.py`, `frames.py` and `data.py`. `device.py`, `web8.py`, `web6.py`, `server.py` and `cli.py` are native code in `airos-tui-sim` (E01's AD-22). `i18n.py` is not a unit: the simulator calls `airos-tui-core-i18n`.
- **Rule:** `airos_tui/screens/` and `airos_tui/cli.py` are not units: the interface and the command lines are new code.
- **Rule:** A unit is ported whole, in the first epic that needs one of its functions, after every unit it imports. The [Capability map](#capability-map) lists the resulting order.
- **Why:** answers analyze's D3 with no. Each epic then closes with its units gated, and each agent claims one unit.

### AD-2 — The code lives in the unit crates
- **Binds:** all
- **Prevents:** a plain crate of product code that every unit's gate counts in its `size`.
- **Rule:** A unit's Rust code lives in its crate's `src/port.rs` and `src/port/` modules. A unit takes the crates of the units it imports as path dependencies.
- **Rule:** Code that is not a unit's port (I/O edges, flows, the interface, the simulator's server) lives in the product crates. Product crates depend on unit crates, never the reverse.
- **Why:** gate counts every file of a plain path dependency and leaves a gated unit crate out (verified, see Context). The layout itself asks for no `[[size]]` decision; AD-4 names the units whose budget E01 and E02 measure.
- **Note (1.1.0):** rust-anything 5.3.1 never recognizes a gated dependency, so `size` counts it whole. E01's AD-21 patches it until a release carries the fix ([E01's design](../tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md#ad-21--rust-anything-with-the-gated-dependency-fix)).
- **Note (1.2.0, 2026-12-16):** rust-anything 6.1.0 carries the fix, and the patches are gone (story 16; AD-21's note in E01's design).

### AD-3 — PyO3 never reaches a binary
- **Binds:** all
- **Prevents:** libpython or mimalloc in the released binaries, and Python needed to build them.
- **Rule:** Each product crate takes unit crates by path in its own `Cargo.toml`, with `default-features = false` (amended on 2026-12-17: the rule named `[workspace.dependencies]`, which nobody used).
- **Rule:** A unit crate sets `default-features = false` on each unit it imports, in its own `[dependencies]`: unit crates sit outside the workspace and cannot inherit.
- **Rule:** The binaries keep the system allocator.
- **Rule:** E09 removes the bindings from every unit crate (the `scaffold` end state) before 3.0.0.
- **Why:** such a binary links no Python (verified, see Context). Until E09, rust-anything records and diffs through the bindings, also for each fix from `main`. A unit on top of another gated unit works: E01's `sim-cfgfile` and `sim-frames` on `sim-data`.
- **Note (1.2.0, 2026-12-16):** one use of pyo3 is written by hand: `struct_error`, in `sim-frames`' `src/port/frames.rs`, loads Python's `struct` so that the bindings can raise `struct.error`. It is compiled only with `python-module`, and E09 removes it with the bindings.

### AD-4 — Python-semantics helpers live in the lowest unit
- **Binds:** E01 to E08
- **Prevents:** copies of one Python rule that drift apart, and a helper crate counted in every unit's `size`.
- **Rule:** Helpers that reproduce Python behavior live in `airos-tui-core-config`: whitespace as `str.isspace`, code-point slicing, floor division, `round`, number text. That unit's module, `core/config.py`, already holds the JS and Python helpers that every device unit imports.
- **Rule:** The simulator keeps its own copy (AD-19): in `airos-tui-sim-data` what its units need, and in `airos-tui-sim` (`pyint.rs`, `pyfloat.rs`, `pytext.rs`) what only its native code does.
- **Rule:** A helper uses a crate where one exists, for example serde_json's `Formatter` for Python's separators and `ensure_ascii`.
- **Rule:** Gate's `size` allows 3 times the Python module's lines plus 50: counted as gate counts them, without blank lines and comments: 764 for `core-config` and 1,211 for `sim-data`, which takes 1,127 (measured on 2026-12-17). IF a builder finds that a port with its helpers exceeds that, THEN the builder stops and the maintainer decides on a `[[size]]` decision.
- **Rule:** Python's `repr()` of a text lives once, in `airos-tui-core-i18n`'s `src/port/repr.rs`, because `tr()` needs it for `{name!r}`. `core-config` and `sim-data` call it (amended in 1.1.0, from E01's design).
- **Rule:** A builder who adds a helper runs `core-config`'s gate again.
- **Note (1.4.0, 2026-12-20):** from E03, a helper goes to the first place that serves: Rust's std, when it gives the same for every value that can arrive; a module of the unit, when only that unit needs it; `core-config`, while it fits its budget; else the lowest unit that all its users already depend on. IF none serves, THEN the maintainer decides on a `[[size]]` decision ([E03's AD-48](../tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md#ad-48--where-a-helper-of-python-goes)).
- **Note (1.3.0, 2026-12-17):** the port of `core-config` with its helpers takes 856 lines, measured. The maintainer accepted a `[[size]]` decision of 4 times the original, 1,002 lines, and the unit writes no JSON: [E02's AD-34](../tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md#ad-34--core-config-keeps-its-own-helpers-over-its-budget). It was not needed: gate counted 735 lines (756 since E02's story 3), with a budget of 785 (`core/config.py` has 245 lines with its `__all__`), so the maintainer signed none. IF a later unit's helpers take `core-config` over that budget, THEN the builder stops and asks for it.

### AD-5 — Errors and messages keep their text (D2)
- **Binds:** all
- **Prevents:** Spanish translations lost to reworded texts, and antenna error bodies that the program reads differently.
- **Rule:** Units record with `--messages`, so diff and gate compare error text. A port returns the original's error class and message, built the same way.
- **Rule:** Before porting, a builder limits the generated inputs to the types that callers pass (declared types, `explore.json`). IF a CPython-only text remains that no caller shows to a user, THEN it becomes a known difference only with the maintainer's yes.
- **Rule:** A unit that takes `Config` has its inputs from a `domain` in its `rust-anything.json` ([E02's AD-36](../tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md#ad-36--how-a-unit-that-takes-config-is-recorded)).
- **Rule:** The simulator's HTTP recording keeps `--error-bodies exact`.
- **Rule:** The airos-tui command line and `--json` are not recorded: the PRD gives them no contract.
- **Rule:** In product crates, a message may hold a text from the OS or from rustls (an errno text, a TLS alert). No recording compares those texts.
- **Why:** the English msgid is the key of `es.json`. The same text keeps its translation (INV-9).

### AD-6 — Two binaries, no front door (D1)
- **Binds:** E01, E02, E09
- **Prevents:** axum and tokio in the binaries, and a binary that falls back to Python (INV-6).
- **Rule:** airos-tui is an interactive TUI. It uses no `app front-door`, `app wire` or `app lift`; hand-written Rust code calls the gated units.
- **Rule:** The simulator is the one server. `app record --http` against the Python simulator and `app replay` against the Rust binary prove its HTTP answers.
- **Rule:** The simulator is not built through a front door either: its device state cannot be split between two processes route by route.
- **Why:** analyze read `app.run(` in `cli.py` as a server. Answers D1. The two binaries themselves are the PRD's.

### AD-7 — `__version__` moves to `core/`
- **Binds:** E01, E02
- **Prevents:** `device/` importing the package root, which holds `cli.py`: the false cycle that made analyze tangle `airos_tui/`, `device/` and `screens/`.
- **Rule:** The first change of E01 moves `__version__` to `airos_tui/core/version.py`. `airos_tui/__init__.py` re-exports it, `pyproject.toml`'s `[tool.hatch.version] path` points to the new file, and AGENTS.md's release line follows. `core/version.py` is not a unit.
- **Rule:** After the move, `analyze` runs again with AGENTS.md's excludes.
- **Rule:** In Rust, the version is the `airos-tui` package's. The `airos-tui` crate passes it to `airos-tui-io`, which builds every User-Agent. Unit code never reads the version.
- **Rule:** The journal comparison ignores the version in the User-Agent (AD-12).

### AD-8 — Recordings never reach a network or the Data folder (INV-3, INV-4)
- **Binds:** E01 to E08
- **Prevents:** traffic sent by `record`, `fuzz` or gate's held-out step when a generated input is a host name or an address, and a recording that truncates the maintainer's `debug.log`.
- **Rule:** Exports that open sockets, speak HTTP, start processes or write files stay in the original: `bridge --keep "<name>: I/O"`. These are the `AirOS` class, discovery's listeners and scans, the firmware download, `start_debug` and `stop_debug`.
- **Rule:** `record` and `fuzz` run with `XDG_DATA_HOME` set to a scratch folder.
- **Rule:** `record` and `fuzz` on the units of `client.py`, `discovery.py`, `firmware.py` and `debuglog.py` run with `--sandbox`. rust-anything has tested `--sandbox` only on macOS: E01 checks it on the uConsole. IF it fails there, THEN those runs go inside `unshare -rn`, as `tests/emu/` does.

### AD-9 — Python order, text and number rules
- **Binds:** E01 to E08
- **Prevents:** recorded cases that differ by key order, set order, a byte offset, a regex engine or a rounding rule.
- **Rule, dicts:** a Python `dict` becomes an `IndexMap` wherever its order can reach output.
- **Rule, sets:** Rust code never outputs a set's iteration order. A Python set whose order reaches output is a bug in the original: the fix lands on `main` (sorted), and the unit is recorded again, as the PRD's rule for fixes says.
- **Rule, text:** lengths, indexes and slices count `char`s. Every unit that takes text records non-ASCII inputs (`record --inputs`), as the PRD's risk table asks.
- **Rule, regexes:** the `regex` crate, with `fancy-regex` only for lookaround or backreferences.
- **Rule, numbers:** Python `int` becomes `i64`.
- **Rule:** The [conventions](#consistency-conventions) give the mechanics (removal, regex translation, rounding, number text).
- **Why:** the PRD's risk to settle before E01: 119 hash-order, 124 string-offset and 55 regex sites.

### AD-10 — No async runtime
- **Binds:** all
- **Prevents:** tokio in one epic and threads in another, and an executor's start time and size.
- **Rule:** Code uses std threads, `std::sync::mpsc` channels and blocking sockets with timeouts.
- **Rule:** No crate of the workspace depends on tokio, async-std, smol, hyper or axum.
- **Rule:** The active scan runs on a bounded pool of std threads, as the Python's `ThreadPoolExecutor` does.
- **Why:** OKR-1, OKR-2 and OKR-4. The Python version also uses threads.

### AD-11 — Flows hold every sequence of requests
- **Binds:** E03 to E08
- **Prevents:** request logic inside screens, where no headless test can drive it and a redesign can change INV-1 behavior.
- **Rule:** `airos-tui-flows` holds every sequence of requests to an antenna: connect and log in, first setup, safe write, Test mode, following the antenna, backups, firmware update.
- **Rule:** Flows ask the user only through a `Prompt` trait. The TUI implements it, and tests script it. E03 defines it.
- **Rule:** One `AirOS` client per Session sends one request at a time, as the Python's lock does.
- **Why:** in Python these sequences live in `screens/` mixins and `cli.py`, and the screens are redesigned.

### AD-12 — The simulator's journal proves INV-1 for requests
- **Binds:** E01 (writes it), E02 to E09 (compare)
- **Prevents:** a discovery or a flow that passes its scenario but sends other requests, keys or values.
- **Rule:** `airos-tui-simulator --journal FILE` writes one JSON line per request received, with at least: the address and port that received it, method, path, query, every header in order, form fields, and multipart parts by name with their sizes.
- **Rule:** E02 compares the journals of `--discover --active-scan --target 127.0.0.x` run by the Python and by the Rust version.
- **Rule:** From E03, each epic runs its journeys with the Python airos-tui and with the Rust airos-tui against the Rust simulator, then compares both journals.
- **Rule:** The comparison normalizes what [E02's contract](../tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml) lists (C12): the User-Agent's version, multipart boundaries, `_=` timestamps and, with no `--seed`, session values. It checks header order and compares header names without case. E02 builds the comparison script.
- **Why:** gate proves the units, which build keys and values. Nothing else proves which requests the I/O code and the flows send, and in what order.

### AD-13 — TLS: rustls with ring (OQ-5)
- **Binds:** E02 to E09
- **Prevents:** OpenSSL at run time (INV-6), aws-lc-rs's build time and size, and a TLS check stricter than the Python's that locks out an antenna.
- **Rule:** rustls 0.23 with the ring provider, TLS 1.2 and 1.3 only.
- **Rule:** Toward an antenna, a custom verifier accepts any certificate and any handshake signature, with no host name check: what the Python's `CERT_NONE` does.
- **Rule:** Toward Ubiquiti's servers, rustls's standard verifier checks the chain against `webpki-roots` and checks the host name.
- **Rule:** IF a handshake with an antenna fails because of the TLS that it offers, THEN the program says that it does not support that antenna's TLS, and offers its HTTP address. The message, and how a failure is told from another, are in [E02's AD-39](../tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md#ad-39--tls-toward-an-antenna).
- **Why:** airOS 8.7.25 offers TLS 1.3 and TLS 1.2 with ECDHE and AES-GCM (verified, see Context); airOS 6.3.26 offers TLS 1.2 with ECDHE-RSA and AES-GCM and refuses TLS 1.3, so E03 opens it (amended in 1.4.0: [E03's AD-59](../tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md#ad-59--an-airos-6-over-https-is-an-antenna-like-any-other)). Not verifying the signature also accepts a self-signed RSA key under 2,048 bits, which ring refuses to verify. Bundled roots need no certificate store on the host. Older airOS 8 releases are OQ-9.

### AD-14 — HTTP: one client of our own
- **Binds:** E02 to E09
- **Prevents:** headers, cookies or redirects that differ from the Python's `http.client`, and a second HTTP stack.
- **Rule:** `airos-tui-io` holds one HTTP/1.1 client on `std::net::TcpStream` and rustls. It reads a response's head with a reader of its own, line by line as the Python's `http.client`, and not with `httparse` (changed on 2026-12-18).
- **Rule:** Toward an antenna, the client opens one connection per request and follows no redirect. It keeps its own cookies.
- **Rule:** Toward an antenna, the client sends the Python's headers in the Python's order: `Host`, `Accept-Encoding: identity`, `Content-Length` (on a POST, or on any request with a body), `User-Agent`, `Accept`, `Connection: close`, `Origin` and `Referer` (on a POST), `Cookie`, `X-CSRF-ID`, then the caller's headers. A caller's header with a name already present replaces that value in place.
- **Rule:** Toward Ubiquiti, the client follows redirects as `urllib` does. Only a flow that the user started calls Ubiquiti (INV-8).
- **Rule:** Every exchange goes through the debug log's redaction (convention "Logging and secrets").
- **Why:** the Python's client has this shape. ureq would need its pool, redirects and default headers turned off, and adds size. With every tolerance on, `httparse` differed from the Python in eight of 48 answers (run in E02's story 6).

### AD-15 — Interface: ratatui on crossterm (OQ-2)
- **Binds:** E03 to E09
- **Prevents:** two interface toolkits, and a live screen that rewrites the whole terminal at each refresh.
- **Rule:** ratatui 0.30 on the crossterm 0.29 backend.
- **Rule:** One UI thread owns the terminal and draws. Workers (polling, discovery, downloads) send it messages on channels. The UI thread waits for keys with a timeout.
- **Rule:** Screens draw only glyphs that the Linux console font holds. A glyph outside that font goes through a fallback table, which E03 sets with the screens' design (OQ-3).
- **Rule:** Screen tests use ratatui's `TestBackend`; whole-program scenarios use tmux.
- **Rule:** E03 builds the widgets: menu, form, text and password input, confirmation, scrollable text.
- **Why:** ratatui writes only the cells that changed (OKR-3) and sets no look before the UX design. ratatui published 0.30.2 in 2026-06; cursive's last release is 0.21.1, from 2024-08. crossterm also serves Windows and macOS after v1.

### AD-16 — Command lines with lexopt
- **Binds:** E01, E02
- **Prevents:** help or error texts in English only (INV-9), and a parser that brings its own.
- **Rule:** `airos-tui` parses its arguments with `lexopt`. The simulator takes its raw arguments from `lexopt` and parses them with a clone of argparse, which its contract C1 asks for ([decision record](../../../docs/decisions/adr-simulator-argparse-clone.md)). The help and error texts of both come from the catalog.
- **Rule:** `--version` prints before the catalog loads (OKR-1).
- **Why:** clap writes its own English texts and adds size. The Python translates argparse's texts through the catalog.

### AD-17 — One catalog
- **Binds:** all
- **Prevents:** two catalogs for two binaries, a plain i18n crate counted in every unit's `size`, and a catalog test that breaks the unit's recordings.
- **Rule:** `airos-tui-core-i18n`, the unit of `core/i18n.py` (E01), holds `tr()`, `N_()` and the language choice. The language comes from `--lang`, then `AIROS_LANG`, then the locale, as in Python.
- **Rule:** From E02, the catalog is `locales/es.json` of `airos-tui-catalog`, a plain crate that only product crates take, and each binary installs it in `core-i18n` as it starts; without it, every text is its English msgid (amended in 1.3.0 by [E02's AD-35](../tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md#ad-35--the-catalog-lives-in-a-crate-and-the-binaries-install-it): a unit with an embedded catalog that returns messages cannot pass gate).
- **Rule:** Until E09, the Rust catalog keeps every entry of the Python's. From E01, a Rust test fails on a msgid that the code uses with no Spanish entry. From E09, it also fails on an entry that no code uses.
- **Rule:** A msgid that a fix on `main` changes is changed in both catalogs.

### AD-18 — A panic ends in a report, not in a lost change
- **Binds:** E02 to E08
- **Prevents:** a bug that loses Pending changes or leaves the terminal in raw mode.
- **Rule:** Release builds unwind (`panic = "unwind"`).
- **Rule:** The TUI runs each user action under `catch_unwind`. After a panic it restores the screen, says what happened and keeps Pending changes.
- **Rule:** A panic hook writes `last-error.txt` (mode 0600) in the Data folder. It is the only one: the program never calls `ratatui::init`, `ratatui::run` or `ratatui::restore`, whose hook leaves the screen also at a panic that `catch_unwind` catches. A guard of the program's own enters and leaves the terminal (amended in 1.4.0: [E03's AD-53](../tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md#ad-53--the-terminal-and-what-a-panic-leaves)).
- **Why:** the Python does this for an unexpected error ([design](../../../docs/design.md#test-mode-and-safe-writes)). The unwind tables cost size, counted under OKR-4.

### AD-19 — The simulator stands apart
- **Binds:** E01 to E09
- **Prevents:** a bug shared by the program and the simulator, which no test could then see.
- **Rule:** Simulator crates (the `sim-*` units, `airos-tui-sim`) depend on no other crate of the workspace except `airos-tui-core-i18n` and, from E02, `airos-tui-catalog`.
- **Rule:** Crates outside the simulator depend on simulator crates only as dev-dependencies, for tests, with one exception. The `airos-tui` package takes `airos-tui-sim` as an optional dependency behind a default feature, `simulator`; the `airos-tui-simulator` binary sets `required-features = ["simulator"]`.
- **Why:** the Python packages are already independent: `airos_simulator/` shares only the catalog.

### AD-20 — Release artifacts and profile
- **Binds:** E02, E09
- **Prevents:** a binary that needs a newer glibc than the host has, and key results measured on a build users do not get.
- **Rule:** Release binaries are static musl builds for `aarch64-unknown-linux-musl` and `x86_64-unknown-linux-musl`, built by GitHub Actions.
- **Rule:** The release profile is `opt-level = "s"`, `lto = "fat"`, `codegen-units = 1`, `strip = true`, `panic = "unwind"`. E02 may change `opt-level`, `lto` and `codegen-units` when `bench.py` shows a better trade-off; `panic` stays `unwind` (AD-18).
- **Rule:** `bench.py` grades OKR-1 to OKR-4 on the released aarch64 binary.
- **Rule:** Nothing goes to crates.io before 3.0.0, when the maintainer publishes the crates that E09 leaves. A 0.x is a GitHub release with a `rust-v` tag, and `cargo install --git` serves Rust users (amended in 1.3.0 by [E02's AD-45](../tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md#ad-45--the-0x-releases), the maintainer's decision of 2026-12-17).
- **Why:** INV-6 on any aarch64 or x86_64 Linux, and the uConsole's 20-minute release build stays out of the iteration loop. The 4 product crates' names and the 26 unit crates' names in the [Capability map](#capability-map) were free on crates.io on 2026-12-13.

## Consistency conventions

| Concern | Convention |
|---|---|
| Unit crates | Folder `rust/units/<package>-<module>/` (`core-config`, `device-radio`, `sim-cfgfile`); crate `airos-tui-<package>-<module>`; end state `scaffold` (AD-1). Each keeps its own `Cargo.lock`. |
| Product crates | `airos-tui-io`, `airos-tui-flows` and `airos-tui-sim` under `rust/crates/`; `airos-tui` under `rust/airos-tui/`. The modules of a crate import each other with no circle, its root and its subfolders included (`rust/airos-tui/tests/modules.rs`). In `airos-tui`, `airos-tui-io` and `airos-tui-flows`: no function has more than 100 lines, but the help's text (clippy's `too_many_lines`, denied in their roots); no file of `src/` has more than 600 lines; and the modules of `airos-tui/src/ui/` use no antenna client (amended in 1.4.0: [E03's AD-47](../tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md#ad-47--the-rules-of-order-hold-for-every-product-crate)). `airos-tui-sim` keeps E01-REQ-64 and E01-REQ-65: no file of more than 900 lines but `http.rs` and `argparse.rs`. |
| Names in Rust | A unit's Rust module and functions keep the Python names, without the leading underscore. Shared nouns keep the PRD's words (`Session`, `PendingChanges`, `TestMode`). |
| Port rules | E01 writes these conventions into `rust/RULES.md` with `rust-anything rules --add`, because every porting prompt reads that file. The spine stays the source: a commit that changes a convention also updates `RULES.md`. |
| Dicts | `IndexMap` where order can reach a request, a file, the screen, JSON or a recording. `del` and `pop` become `shift_remove`, never `swap_remove`. `HashMap` only for lookups. |
| Sets | `BTreeSet` or a sorted `Vec`. A set order that reaches output in Python is a fix on `main` (AD-9). |
| JSON | serde_json with `preserve_order`. Files and request bodies are written as the Python writes them (separators, `ensure_ascii`, indent): the program's indented ones with serde_json's `PrettyFormatter`, and `auto-update.json`, in one line and in ASCII, with a formatter that E08 writes; the simulator's by `sim-data`. |
| Text | `char` counts for lengths, indexes and slices; code never slices a `&str` at a Python index. Python's whitespace (`str.isspace` adds U+001C to U+001F to Rust's) and `isdigit`, `isalpha`, `isalnum` through helpers: `core-config`'s in the program, `sim-data`'s and `pytext.rs`'s in the simulator (AD-19). |
| Regexes | A unit's pattern is a `Pattern` of `core-config`, compiled once, whose `\d`, `\s` and `\w` are Python's. It leaves the rest as the `regex` crate has it, so write `\S`, `\D` and `\W` as `[^\s]`, `[^\d]` and `[^\w]`, and a `\b` before a word char as the char that may go before it (`[^>\w]id=`): there is no lookbehind. With IGNORECASE, put `(?i:…)` on the words alone, with no `\w` inside, and write Python's `i` as `[iİı]`. The simulator, which may not take `core-config` (AD-19), compiles its own once (`LazyLock`). `re.match` anchors with `\A`; `re.fullmatch` becomes `\A(?:…)\z`. Python's `$` without MULTILINE also matches before a final `\n`: `\n?\z`. A `bytes` pattern becomes `regex::bytes` with `(?-u)`. |
| Numbers | An int beyond `i64` becomes a known difference only with the maintainer's yes. Floor `//` and `%` through helpers; `round()` becomes `round_ties_even`; float and int text through helpers that match Python's `repr` and `int()`. |
| Errors | Unit exports return `Err("<python.dotted.Class>: <message>")` with the original's text (AD-5). `airos-tui-io` defines the error enum (`AirOSError`, `AuthError`, `SetupRefused`, I/O errors, and `Bug` for a class that E02's C10 does not name) and one function that maps a unit's `Err` text to it by its class prefix. Flows and the interface use that enum. |
| Messages | Every user-facing text goes through `tr()` or `N_()` of `airos-tui-core-i18n`, with `{name}` placeholders as in Python. One that the Python writes in pieces, one a line, is a `concat!` of the same pieces: whole, gate's `literals` takes it for a recorded value. A new text gets its Spanish entry in the same change. |
| Clock and random | Units that read the clock or random numbers record with `--pin-clock` and read `src/port/pinned.rs`. `airos-tui-io` defines a `Clock` trait (E02) for product code that tests need to drive; the simulator keeps its own. |
| Logging and secrets | Only the `airos-tui-io` HTTP client writes request or response text, to `debug.log`, through `core-debuglog`'s redaction (INV-4). |
| Data folder | `airos-tui-io` owns the Data folder's files and formats (INV-5). It takes the path from one function in `core-config`'s port (`$XDG_DATA_HOME/airos-tui/`, else `~/.local/share/airos-tui/`). It creates the Data folder and the backups folder with mode 0700. It opens backups, `debug.log`, `recent.json`, `last-error.txt` and, from E03, `settings.json` (the colors; [E03's C20](../tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml)) with mode 0600 (`OpenOptionsExt::mode`), then sets 0600 on the open file (`File::set_permissions`), as the Python's `fchmod` does. |
| Lints | Every product crate has `#![forbid(unsafe_code)]`; every unit's `src/port.rs` keeps the `#![forbid(unsafe_code)]` that rust-anything writes, which also covers `src/port/`. Workspace clippy denies `unwrap_used`, `expect_used`, `panic`, `todo` and `unimplemented` outside tests. CI runs `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo clippy --manifest-path rust/units/<unit>/Cargo.toml --all-targets -- -D warnings` on every unit, as it is and again with `--features python-module`, which covers its Python bindings (INV-7). |
| Tests | `cargo test` for Rust, including flows against `airos-tui-sim` in-process on 127.0.0.160 to 127.0.0.199, which no Python suite uses. What the tests of two crates share (the repository's Python, `left_out`, `Rng`, `Scratch`) is in `airos-tui-testing`, under `rust/crates/`, which a crate names only in its `[dev-dependencies]`: no program links it. Whole-program scenarios are Python scripts that drive tmux, under `tests/e2e/`, with no third-party Python packages. |
| Screen markers | A screen that `bench.py` or an e2e scenario drives keeps a stable title and key path. A change to either updates the script in the same commit. |
| Unit crate code | `src/port.rs` holds only the recorded exports: `refresh` binds every `pub fn` there. Helpers, tables and native code of a unit crate live in modules under `src/port/` (E01's AD-24). |
| Port parameters | A port keeps the bridge's parameter types: `serde_json::Value` for a `dict` or an unhinted parameter. It answers a value of the wrong shape as the original does, through the helpers; an own typed parameter would turn `AttributeError` into `TypeError` (E01's AD-24). |
| Language | Code, comments, documents and plans in English. Spanish only in the catalog, and in a device's own texts that the simulator's data copies. |
| Gated again | A change in a unit (its port, tests, `Cargo.toml`, `Cargo.lock` or recording), a `refresh`, or another version of rust-anything gates that unit again and then every unit that depends on it, in dependency order, before the commit (INV-2). A change in any `.rs` of `airos-tui-testing` gates each unit that takes it. A change of `es.json`, which is `airos-tui-catalog`'s, gates no unit. |
| Unit folders | `sh rust/unit.sh UNIT COMMAND…` runs `build`, `diff` and `gate`, locally and in CI, with `CARGO_TARGET_DIR` set to the unit's own `target/`, and stops at the first that fails. With a shared one, a unit's `build` can fail because of another's, and `diff` then passes on the module of before ([E02's AD-33](../tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md#ad-33--a-target-folder-for-each-unit)). |
| Catalog | `airos-tui-catalog` holds the only `es.json` under `rust/`, and nothing else. Only product crates depend on it, `airos-tui` and `airos-tui-sim`, and each gives it to `core-i18n`'s `install` before `set_language`. With none installed, every text is its English msgid: a unit's test that wants Spanish installs a catalog of its own. No unit includes a file from outside its crate, in its tests either: a test reads it at run time. A text that only the Rust uses goes only in this `es.json` ([E02's AD-35](../tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md#ad-35--the-catalog-lives-in-a-crate-and-the-binaries-install-it)). |
| Configurations in recordings | A unit that takes `Config` is recorded from a `domain` in its `rust-anything.json`: a seeded `generator` script in the unit's folder, with odd values and non-ASCII texts, where each configuration is a plain `dict` of texts, never a `{"$object": "Config"}`, which records wrong answers; so `--from-tests` is not used on it. The domain never lists every value of every parameter (held-out needs something new to try), and has those of a parameter whose size drives the original's time. Any unit's domain leaves out the values that only its dependencies write: gate's `literals` reads their code too, also when they are gated, where `size` leaves them out. The port turns that `dict` into a `Config` with `Config::from_value`. An export that changes its `Config`, returns one, or calls more of it than `get`, `keys` and `in`, stays in Python and has a live test ([E02's AD-36](../tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md#ad-36--how-a-unit-that-takes-config-is-recorded)). |
| What gate does not see | `bridge` leaves out a class that it cannot carry, some signatures and, with no message, a `_name` that the module's `__all__` lacks. Each module that an epic's contract lists has an `__all__`, from the commit that takes the `#` off its line, before its unit exists: its public names, and the `_names` that the contract lists for it (E02's C15). No other module has one (`core/i18n.py`, the simulator's). `tests/test_layers.py` checks both. What still does not cross has a live test in the unit's `tests/`: the same inputs to the Rust and to `python3 -I` on the repository's module, failing when `python3` is missing. CI runs them on the runner's Python, 3.12.3: what changes with the version is compared only on 3.15.3, which the port follows, or in both forms. The plan of the unit's story lists what `bridge` left out ([E02's AD-37](../tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md#ad-37--what-gate-does-not-see-is-compared-with-the-python)). |

## Stack

Versions checked on crates.io on 2026-12-12; each is the latest stable release. Builds use Rust 1.99.1 (the uConsole's) with edition 2024. The minimum Rust version is 1.97, the one rust-anything writes in the unit crates.

| Name | Version | Use |
|---|---|---|
| rust-anything | 6.1.0, the GitHub release, checked on 2026-12-16 (5.3.1 until then) | Bridge, record, diff, gate; `app record` and `app replay` for the simulator |
| pyo3 | 0.30.1 | Unit crates' bindings only, generated by rust-anything, but for `struct_error` in `sim-frames` (2026-12-16; E09 removes it with them); never linked into a binary (AD-3) |
| rustls | 0.23.49 | TLS 1.2 and 1.3, ring provider (AD-13), deprecated since 0.23.48 for lack of post-quantum algorithms (E02's AD-39) |
| ring | 0.17.14 | Crypto provider for rustls; random numbers (multipart boundaries) |
| webpki-roots | 1.0.12 | Roots for Ubiquiti's servers (AD-13), from E08 |
| ratatui | 0.30.2 | Interface (AD-15) |
| crossterm | 0.29.0 | Terminal backend (AD-15) |
| unicode-width | 0.2.3 | Text width on screen |
| lexopt | 0.3.2 | `airos-tui`'s command line; the simulator's raw arguments (AD-16) |
| indexmap | 2.15.0 | Ordered maps (AD-9) |
| serde, serde_json | 1.0.230, 1.0.157 | JSON with `preserve_order` |
| regex | 1.13.2 | Regexes (AD-9) |
| fancy-regex | 0.21.0 | Only patterns with lookaround or backreferences |
| md-5 | 0.11.0 | The firmware check (the MAC's md5) and the downloaded file's md5 |
| nix | 0.32.0 | Socket options, `IP_PKTINFO`, `getifaddrs`; E02 receives CDP and LLDP with it, with `PACKET_ADD_MEMBERSHIP` declared through its `sockopt_impl!` (it cannot send: it has no safe `sockaddr_ll`) |
| rustix | 1.1.6 | Opens E02's packet sockets with their protocols |
| dns-lookup | 4.0.2 | `getaddrinfo` for IPv4 alone, as the Python's discovery asks it, from E02 (2026-12-18) |
| signal-hook | 0.3.18 | Ctrl+C as a flag, from E02 |
| jiff | 1.1.1 | Local time: the simulator's (E01's AD-31), the debug log's and `last-error.txt`'s (E02) |
| pnet_datalink | 0.35.0 | The simulator's CDP and LLDP frames (E01's AD-30) |
| Python | 3.10+ | The reference until E09; the test scripts and `bench.py` also after E09 |

## Structural seed and operations

**Layout:**

```text
rust/                         Cargo workspace root, and rust-anything's folder
  Cargo.toml                  members: airos-tui, crates/*; exclude: units
  RULES.md audit.jsonl app-cases/     (rust-anything; DECISIONS.md and obligations-decisions.toml, only once a decision is signed)
  units/                      one rust-anything crate per Python module
    core-i18n/ core-config/ core-validation/ core-debuglog/
    device-network/ ... device-radio/
    sim-cfgfile/ sim-frames/ sim-data/
  crates/
    airos-tui-catalog/        es.json (E02)
    airos-tui-io/             (E02)
    airos-tui-flows/          (E03)
    airos-tui-sim/
    airos-tui-testing/        what the tests share; no program links it (E02)
  airos-tui/                  airos-tui: TUI, CLI; bins airos-tui, airos-tui-simulator
tests/                        Python suites, e2e (tmux) and bench.py, as today
```

**A unit's life cycle:**

```mermaid
flowchart LR
  B["bridge --end-state scaffold"] --> R["record --messages, from tests or a domain"]
  R --> P["port: src/port.rs"]
  P --> D["build, diff"]
  D --> G{gate}
  G -- fails --> P
  G -- passes --> W["product crates call it"]
  W -. "fix on main" .-> R
  W --> X["E09: bindings removed"]
```

rust-anything's optional steps `shadow` and `enable` run inside the Python app, and no commit holds their blocks (E01's AD-23).

**Environments:**

- Development on the uConsole (aarch64): debug builds while iterating; release builds only for `bench.py` and releases.
- CI on GitHub Actions: today's Python suites, plus `cargo fmt --check`, `cargo clippy` (workspace and units, convention "Lints") and `cargo test` from E01, and the rust-anything checks of E01's AD-32.
- Releases: GitHub releases (static musl binaries with checksums), and crates.io from 3.0.0 (AD-20). PyPI stays at the last Python release (E09).

**Operational envelope:** a local tool. It has no servers, backups, scaling, service levels or metered services, so it has no cost bounds. Nothing reaches Ubiquiti unless the user asks (INV-8).

**Checks before shipping:**

- Each unit: `rust-anything gate` (INV-2).
- The simulator: `app replay` at 100 %.
- Discovery and each journey: the journal comparison (AD-12) and the tmux scenario.
- Each 0.x: `bench.py` on the released binary.
- From E03: `emu6` against the Rust version, over HTTP and over HTTPS (E03's AD-60; amended in 1.4.0).
- At E09: `emu8` against the Rust version.

**Core entities** (names and relationships only):

```mermaid
erDiagram
  ANTENNA ||--o{ SESSION : "logged in through"
  ANTENNA ||--|| DEVICE_CONFIGURATION : holds
  ANTENNA ||--|| LIMITS : reports
  ANTENNA ||--o| TEST_MODE : runs
  DISCOVERED_DEVICE }o--|| ANTENNA : "is found as"
  SESSION ||--o{ PENDING_CHANGES : prepares
  PENDING_CHANGES }o--|| DEVICE_CONFIGURATION : "apply on"
  PENDING_CHANGES ||--o| TEST_MODE : "applied with"
  DATA_FOLDER ||--o{ BACKUP : keeps
  BACKUP }o--|| DEVICE_CONFIGURATION : copies
  SIMULATOR ||--|| ANTENNA : "stands in for"
  UNIT }o--|| MESSAGE_CATALOG : "translates through"
```

## Contract index

| Contract | Status | Owning epic | Canonical path |
|---|---|---|---|
| Unit crates: layout, names, features (AD-1 to AD-3) | Settled here | E01 | `rust/units/` |
| Message catalog and `tr()` (AD-17) | Settled here | E01 | `rust/units/core-i18n/`; its texts, from E02, `rust/crates/airos-tui-catalog/` |
| Port rules for agents (conventions) | Settled here; E01 copies them | E01 | `rust/RULES.md` |
| Simulator command line, including `--journal` and a deterministic mode | Settled | E01 | [contract.yaml](../tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml) (C1, C5) |
| Request journal: line format (AD-12 lists the minimum fields) | Settled | E01 | [contract.yaml](../tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml) (C2) |
| How the Python suites run against the Rust simulator | Settled | E01 | [contract.yaml](../tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml) (C3, C4) |
| Journal comparison script | Settled | E02 | [contract.yaml](../tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml) (C12) |
| HTTP transport, antenna client (`AirOS`), error enum, `Clock` and stop flag in `airos-tui-io` | Settled | E02 | [contract.yaml](../tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml) (C8 to C11, C15); amended by [E03's](../tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml) (`http_transport`, `airos_client`, `errors`, `searches`, `unit_seam`) |
| Command line of `airos-tui` in the 0.x | Settled | E02 | [contract.yaml](../tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml) (C14); the interface's, [E03's](../tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml) (`command_line`) |
| Data folder: files and formats | Inherited (INV-5) | E02 | [docs/design.md](../../../docs/design.md#the-connection-screen-first-setup-and-the-interface); `settings.json` and forgetting the recent devices, [E03's](../tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml) (C20) |
| Session in `airos-tui-flows` | Settled | E03 | [contract.yaml](../tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml) (C16) |
| `Prompt` trait between flows and the TUI | Settled | E03 | [contract.yaml](../tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml) (C17) |
| Live readings: one loop for every reading that repeats | Settled | E03 | [contract.yaml](../tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml) (C18) |
| Commands and events between the interface and the session's thread | Settled | E03 | [contract.yaml](../tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml) (C19) |
| Journeys: how the journal comparison drives both interfaces | Settled | E03 | [contract.yaml](../tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml) (C21) |
| `bench.py` steps through the live screens | Settled | E03 | [contract.yaml](../tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml) (C22); [tests/bench/bench.py](../../../tests/bench/bench.py) |
| Pending changes and Test mode in flows | To define | E04 | E04's `arch-epic` |

## Capability map

Units go in import order (AD-1). E01 to E03 and E05 port units; E04 and E06 to E08 port none, and add flows and screens on top of gated units.

| Epic | Capabilities | Units it ports | Product crates it builds | Decisions |
|---|---|---|---|---|
| E01 | CAP-1 | `core-i18n`; `sim-cfgfile`, `sim-frames`, `sim-data` | `airos-tui-sim`; `airos-tui` with the `airos-tui-simulator` binary | AD-1 to AD-9, AD-12, AD-16, AD-17, AD-19 |
| E02 | CAP-2, CAP-3 | `core-config`, `core-debuglog`, `core-validation`, `device-network`, `device-limits`, `device-client`, `device-discovery` | `airos-tui-catalog`; `airos-tui-io` (HTTP, TLS, discovery sockets, Data folder, debug log, error enum); `airos-tui` (`--version`, `--discover`, both languages) | AD-10, AD-12, AD-13, AD-14, AD-16, AD-18, AD-20 |
| E03 | CAP-4, CAP-5, the antenna's own discovery (CAP-3) | `device-templates`, `device-netmode`, `device-services`, `device-wireless`, `device-firmware`, `device-system`, `device-status`, `device-stations`, `device-graphs`, `device-airview`, `device-tools` | `airos-tui-flows` (Session, connect); `airos-tui` (the TUI base and the screens that only read) | AD-11, AD-12, AD-15 |
| E04 | CAP-6, the quick settings (CAP-7) | none (its units are gated) | Flows: safe write, Test mode, following the antenna, local backup; their screens | AD-11, AD-12 |
| E05 | CAP-7 | `device-firewall`, `device-dhcp`, `device-advnet`, `device-radio` (the radio row imports them) | Wireless flows and screens | AD-11, AD-12 |
| E06 | CAP-8 | none | Network flows and screens | AD-11, AD-12 |
| E07 | CAP-9 | none | Services and System flows and screens | AD-11, AD-12 |
| E08 | CAP-10, CAP-11 | none | The Ubiquiti client and firmware download in `airos-tui-io`; maintenance and first-setup flows and screens | AD-13, AD-14 |
| E09 | CAP-2 (3.0.0), CAP-12 | Bindings removed from every unit (AD-3) | Release of all crates | AD-3, AD-20 |

## Explicitly deferred decisions

[E01's design](../tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/arch-epic-simulator-in-rust.md) settled every row that E01 owns (its AD-21 to AD-32), on 2026-12-13. [E02's design](../tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md) settled the rows that E02 owns or that E01 left to it (its AD-33 to AD-45), on 2026-12-17. [E03's design](../tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md) settled the rows that E03 owns, and the first half of OQ-6 (its AD-46 to AD-61), on 2026-12-20.

| Decision | Owner | Revisit when |
|---|---|---|
| Whether `device.py`, `web8.py` and `web6.py` of the simulator are units or native code | E01 | Before E01's first simulator unit |
| How the Python suites run against the Rust simulator: `enable`, and an environment variable that names the binary for the suites that start it as a process | E01 | Before E01's done-when |
| When a gated unit uses `shadow` or stays enabled in the Python (`enable` edits Python files; the maintainer decides) | E01 | The first gated unit |
| The simulator's deterministic mode (seeded sessions and data) and multi-request cases for `app record --http` | E01 | The first `app record --http` |
| Check that a unit on top of another gated unit records, diffs and gates, with the dependency's `default-features = false`: first one unit that imports another (E01), then one that takes another unit's type in its signature (`Config`, E02) | E01, then E02 | E01's first unit that imports another unit |
| How msgid literals and the embedded `es.json` pass gate's `literals` and `size` checks (`// recorded-literal:` marks or another way) | E01 | `core-i18n`'s first gate |
| CI jobs for rust-anything (`map --check`, gates) | E01 | The first Rust commit |
| Packet sockets for CDP and LLDP, to send (simulator) and to receive (discovery): nix's safe API or `pnet_datalink`. E01's choice binds E02. | E01, binding E02 | When the simulator's announcements are ported |
| Local time and time zones (the simulator's status times, `debug.log`, `last-error.txt`, the daily firmware check): std only, or a date crate. E01's choice binds E02. | E01, binding E02 | The first local timestamp |
| The release profile's values after `bench.py` (AD-20) | E02 | The first 0.x |
| The message for an antenna whose TLS rustls does not support (AD-13) | E02 | The HTTPS client |
| What the program offers when a change would leave an airOS 6 only on HTTPS (the PRD's OQ-6, its second half; E03's AD-59 settled the first: such an antenna opens where rustls can) | E04 | Its first flow |
| Whether `emu6` serves airOS 6.3.26's web over plain HTTP (the PRD's OQ-7) | E03 | E03 |
| The `Prompt` trait, the widget set and the glyph fallback table | E03, with the screens' design (OQ-3) | Before E03's first screen |
| Pending changes and Test mode in flows | E04 | Before E04's first flow |
| E05 to E07: no decision at spine level; each `arch-epic` covers its page flows and screens | E05, E06, E07 | Each epic's start |
| Proxy variables (`HTTPS_PROXY`) toward Ubiquiti, which `urllib` honors | E08 | The firmware download |
| Removing the bindings, joining the units into fewer crates, what goes to crates.io and in which order, the last PyPI release's notice | E09 | E09's start |
| Pinning each antenna's certificate (trust on first use) | After v1 | A user asks; it changes the Data folder |

## Open questions

- **OQ-8 — airOS 6 over TLS 1.2 (answered on 2026-12-20):** airOS 6.3.26 in `emu6` speaks TLS 1.2 with `ECDHE-RSA-AES256-GCM-SHA384` when offered only what rustls has, and refuses TLS 1.3. The Rust search opens it and reads its web. The maintainer took airOS 6 over HTTPS into v1 ([E03's AD-59](../tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md#ad-59--an-airos-6-over-https-is-an-antenna-like-any-other)); the PRD follows. Older airOS 6 releases were not tried: E03's open question.
- **OQ-9 — TLS on older airOS 8 releases:** only airOS 8.7.25 was checked. In TLS 1.2, rustls offers no RSA key exchange and no CBC suite, so an older web that allows only those fails the handshake (AD-13 then shows its message). Who: the maintainer, from any older airOS 8 image available locally (its lighttpd and OpenSSL configuration), with no real device. E02's message (its AD-39) does not depend on the answer; not blocking.
