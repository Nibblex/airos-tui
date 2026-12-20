---
type: epic
title: "Binary and discovery"
parent: initiative-rust-port
covers: [E02, CAP-2, CAP-3]
okrs: [OKR-1, OKR-4]
invariants: [INV-1, INV-2, INV-3, INV-4, INV-5, INV-6, INV-7, INV-8, INV-9]
sources: [_bmad-output/initiative-rust-port/initiative-rust-port.md]
companions: [_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml]
after: []
refined: true
risk: high
---

# Binary and discovery

## Description

The `airos-tui` binary arrives with `--version`, English and Spanish, the Data folder, the debug log and `--discover`: Ubiquiti discovery, CDP, LLDP and the active search ([PRD, E02](../../prd-rust-port/prd-rust-port.md#e02-binary-and-discovery)). It gates `core-config`, `core-debuglog`, `core-validation`, `device-network`, `device-limits`, `device-client` and `device-discovery`. It moves the message catalog to `airos-tui-catalog`, and builds `airos-tui-io`: the HTTP client on rustls with ring, the discovery sockets, the Data folder, the debug log and the error enum ([E02's design](arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md), [contract.yaml](arch-epic-binary-and-discovery/contract.yaml)). It ships as the first 0.x, on GitHub only.

## Outcome

The maintainer runs the Rust `airos-tui --discover` in the field (UJ-1's first step) from one static binary that starts in under 50 ms and weighs 15 MB or less (OKR-1, OKR-4 Passable).

## OKRs

| ID | Measure | Baseline | Passable | Good | Excellent | How Measured | Owning Stories |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OKR-1 — Start | `airos-tui --version`, median of 20 runs | 593 ms (490 ms on 2026-11-16) | < 50 ms | < 20 ms | < 10 ms | `bench.py` on the uConsole, at each 0.x release and at 3.0.0 | 7, 10 |
| OKR-4 — Size | The stripped aarch64 `airos-tui` binary (the simulator's binary not counted), against Python 3.10+, `dialog` and the 2.9 MB package | Python 3.10+, `dialog` and the package | ≤ 15 MB | ≤ 8 MB | ≤ 4 MB | `bench.py`, at each release | 10 |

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

The ground that every unit stands on (AD-33, AD-35, AD-37; C13, C15):

- **E02-REQ-01 — Own target folder:** `rust/unit.sh UNIT COMMAND…` shall run each command with a target folder that no other unit uses.
- **E02-REQ-02 — First failure:** IF a command of `rust/unit.sh` fails, THEN the script shall exit with an error before the next command.
- **E02-REQ-03 — CI's builds:** CI's `rust` job shall build and diff every unit through `rust/unit.sh`.
- **E02-REQ-04 — One catalog:** `airos-tui-catalog` shall hold the only `es.json` under `rust/`.
- **E02-REQ-05 — Installed, not embedded:** `airos-tui-core-i18n` shall translate only with the catalog that its `install` was given.
- **E02-REQ-06 — No catalog:** IF no catalog is installed, THEN `tr` shall return the English msgid.
- **E02-REQ-07 — Simulator's texts:** `airos-tui-simulator` shall keep every text that it shows today, in English and in Spanish.
- **E02-REQ-08 — Public names:** Each Python module that this epic ports shall list in `__all__` its public names and those that C15 gives it.
- **E02-REQ-09 — Rules for the next units:** `rust/RULES.md` shall hold the rules of AD-33, AD-35, AD-36 and AD-37.

The units (AD-34, AD-36, AD-37; C15):

- **E02-REQ-10 — Gated units:** Each of this epic's seven units shall pass `rust-anything gate` of 6.1.0 locally, recorded in `rust/audit.jsonl` (INV-2).
- **E02-REQ-11 — One signed size:** `core-config` shall pass gate's `size` with a `[[size]]` decision of `max = 4` that the maintainer confirms at its first gate.
- **E02-REQ-12 — Over the budget:** IF a unit's port exceeds its `size` budget, THEN the builder shall stop and ask the maintainer.
- **E02-REQ-13 — Configurations recorded:** Each recording of a unit that takes `Config` shall hold every configuration as a plain `dict` from a `domain`.
- **E02-REQ-14 — What the bridge drops:** The plan of each unit's story shall list every function and class that `bridge` left out.
- **E02-REQ-15 — Compared with the Python:** Each ported function or class that `bridge` left out shall have a test that compares it with the Python module.
- **E02-REQ-16 — No Python, no pass:** IF `python3` is missing, THEN each test that compares with the Python shall fail.
- **E02-REQ-17 — Two assumptions:** WHEN `device-limits` and `device-client` are first bridged, the builder shall check the design's table against what `bridge` exports.
- **E02-REQ-18 — No I/O in a unit:** The Rust port of each unit shall open no socket, file or process.
- **E02-REQ-19 — Discovery's seam:** The units shall give `airos-tui-io` the functions and the network type that C15 lists, with their I/O as a parameter.

`airos-tui-io` (AD-38, AD-39, AD-42, AD-44; C8 to C11):

- **E02-REQ-20 — Same requests:** `airos-tui-io` shall send each request with the Python's headers, header order and `Host` (INV-1).
- **E02-REQ-21 — End of a body:** `airos-tui-io` shall end a body at its `Content-Length`, at its last chunk or, with neither, where the stream ends.
- **E02-REQ-22 — Failures told apart:** IF a request fails, THEN `airos-tui-io` shall return the error of C8 that names the cause.
- **E02-REQ-23 — Any certificate:** `airos-tui-io` shall connect over TLS 1.2 and 1.3 to an antenna with any certificate, RSA 1024 included.
- **E02-REQ-24 — Old TLS:** IF an antenna's web answers only over a TLS that rustls does not support, THEN `AirOS::probe` shall return AD-39's first text.
- **E02-REQ-25 — The client:** `airos-tui-io` shall give the later epics the `AirOS` client of C9, with `new`, `raw`, `probe` and `base`.
- **E02-REQ-26 — One error type:** `airos-tui-io` shall turn each `Err` text of a unit into the variant that C10 gives its class.
- **E02-REQ-27 — Clock and stop flag:** `airos-tui-io` shall give discovery and the later epics the `Clock` and the stop flag of C11.
- **E02-REQ-28 — Private files:** `airos-tui-io` shall create the Data folder and the backups folder with mode 0700, and its private files with mode 0600 (INV-4).
- **E02-REQ-29 — Same files:** `airos-tui-io` shall read and write `recent.json` in the Python's format (INV-5).
- **E02-REQ-30 — Debug log:** WHILE `--debug` is on, `airos-tui-io` shall write each exchange to `debug.log` through `core-debuglog`'s redaction (INV-4).
- **E02-REQ-31 — Panic report:** IF the program panics, THEN its panic hook shall write `last-error.txt` in the Data folder.
- **E02-REQ-32 — OpenSSL in the tests:** `tests/tls_front.py` shall end TLS with OpenSSL before a plain simulator, with the versions, ciphers and key that a test asks for.

`airos-tui --discover` (AD-39 to AD-41, AD-44; C14):

- **E02-REQ-33 — Ubiquiti discovery:** WHEN run with `--discover`, `airos-tui` shall list the airOS antennas that answer Ubiquiti discovery, as the Python does.
- **E02-REQ-34 — CDP and LLDP:** WHILE it listens with raw sockets, `airos-tui` shall add to its list the airOS antennas that announce themselves by CDP or LLDP.
- **E02-REQ-35 — No promiscuous mode:** `airos-tui` shall hear CDP and LLDP by joining their four multicast groups on every interface but `lo`.
- **E02-REQ-36 — No privilege:** IF the raw sockets cannot be opened, THEN `airos-tui` shall say so and go on with the other searches.
- **E02-REQ-37 — Active search:** WHEN run with `--active-scan`, `airos-tui` shall list the airOS antennas whose web answers, told apart as AD-41 says.
- **E02-REQ-38 — Spaced connections:** The active search shall open at most 40 new connections a second.
- **E02-REQ-39 — Old TLS noted:** IF addresses answer with a TLS that rustls does not support, THEN `airos-tui` shall name them in one note after its list.
- **E02-REQ-40 — Ctrl+C:** WHEN the first Ctrl+C arrives, `airos-tui` shall show within 0.5 s what it has found.
- **E02-REQ-41 — Second Ctrl+C:** WHEN a second Ctrl+C arrives, `airos-tui` shall exit with status 130.
- **E02-REQ-42 — Command line:** `airos-tui` shall take C14's options, with their values and defaults.
- **E02-REQ-43 — Outputs:** `airos-tui` shall write the list or the JSON to standard output, and everything else to standard error.
- **E02-REQ-44 — Exit codes:** `airos-tui` shall end with the exit codes of C14.
- **E02-REQ-45 — Two languages:** `airos-tui` shall show its help, errors and results in the language that the user chose (INV-9).
- **E02-REQ-46 (OKR-1) — Version first:** `airos-tui --version` shall print its version before it reads a file or installs the catalog.
- **E02-REQ-47 — Only searches:** IF run with neither `--discover` nor `--active-scan`, THEN `airos-tui` shall say that this version only searches.
- **E02-REQ-48 — Known limit:** `docs/design.md` shall say that the static binary resolves names only with `/etc/hosts` and DNS.
- **E02-REQ-49 — Namespace suite in CI:** CI's `rust` job shall run `tests/test_neighbors_netns.py` with the Rust program.

The journal comparison (AD-43; C12):

- **E02-REQ-50 — Same traffic:** The Python and the Rust `airos-tui` shall leave matching journals in every case that AD-43 lists (INV-1).
- **E02-REQ-51 — A difference:** IF two journals differ, THEN `tests/compare_journals.py` shall exit with 1 and show the case, the entry and both lines.
- **E02-REQ-52 — Nothing compared:** IF a case lacks its named entry, its exit code or its simulator, THEN `tests/compare_journals.py` shall exit with 2.
- **E02-REQ-53 — The script tested:** The battery shall test that the script passes two equal journals and fails a header that was changed, moved or removed.
- **E02-REQ-54 — Comparison in CI:** CI's `rust` job shall run `tests/compare_journals.py`.

The first 0.x (AD-45):

- **E02-REQ-55 — Release build:** WHEN the maintainer pushes a `rust-v<version>` tag, the release workflow shall build static musl binaries of both programs for aarch64 and x86_64.
- **E02-REQ-56 — Draft:** The release workflow shall leave the binaries and their `SHA256SUMS` in a draft release.
- **E02-REQ-57 — Wrong tag:** IF the tag's version is not that of `rust/airos-tui/Cargo.toml`, THEN the release workflow shall fail before it builds.
- **E02-REQ-58 — Bad binary:** IF a binary is not static, or `airos-tui --version` prints another version, THEN the release workflow shall fail.
- **E02-REQ-59 — PyPI untouched:** IF a release's tag does not start with `v`, THEN `publish.yml` shall build nothing.
- **E02-REQ-60 — Python stays the latest:** WHEN a 0.x is published, GitHub shall still show the Python's last release as the latest.
- **E02-REQ-61 — Not on crates.io:** Every crate under `rust/` shall keep `publish = false` until 3.0.0.
- **E02-REQ-62 (OKR-1) — Start measured:** `bench.py --only start,size` shall measure Start on the released aarch64 binary, on the uConsole.
- **E02-REQ-63 (OKR-4) — Size measured:** `bench.py --only start,size` shall measure Size on the released aarch64 binary.
- **E02-REQ-64 — Measures published:** The first 0.x's release notes shall give both measures.
- **E02-REQ-65 — How to install:** README.md shall tell how to install the binary with its checksum, and how to install with `cargo install --git`.

The closing stories ([retrospective](epic-binary-and-discovery-retrospective.md), actions 2, 3 and 6). First, the proof:

- **E02-REQ-66 — The followed Python:** CI's `rust` job shall run every `cargo test` and every unit's `diff` with Python 3.15.3.
- **E02-REQ-67 — No silent skip:** IF a Rust test leaves out a part because of the Python it finds, THEN CI's `rust` job shall fail.
- **E02-REQ-68 — Random searches:** IF the two programs differ in a random search or command line, THEN CI's `rust` job shall fail.
- **E02-REQ-69 — Nothing proved:** IF the searches over HTTP, over HTTPS, by datagrams or by both together list no antenna, THEN the random comparison shall exit with 2.
- **E02-REQ-70 — HTTPS listed:** The random comparison shall compare what both programs list for antennas that answer over HTTPS.
- **E02-REQ-71 — Static build:** WHEN a push to `rust-port` changes anything in `rust/` but its documents, the release workflow shall build and check the static binaries.
- **E02-REQ-72 — Cut connections:** `airos-tui-io`'s tests shall check the error of a request that is cut while it is sent or answered.
- **E02-REQ-73 — Same limits:** `airos-tui-io`'s tests shall compare the active search's times, workers and pace with the Python module's constants.
- **E02-REQ-74 — Panic hook:** IF `airos-tui` starts without its panic hook, THEN a test shall fail.
- **E02-REQ-75 — Differences listed:** `docs/design.md` shall list every difference of the command line that the random comparison lets pass.

The order of the code:

- **E02-REQ-76 — Same behavior:** Story 12's builder shall change no output, exit code, request, file or message of `airos-tui`.
- **E02-REQ-77 — Short functions:** Except for the help's text, no function in the `src/` of `airos-tui` or `airos-tui-io` shall exceed 100 lines.
- **E02-REQ-78 — Apart from the search:** `airos-tui` shall keep its User-Agent, its stop at Ctrl+C and its error text outside the module of `--discover`.
- **E02-REQ-79 — No cycles:** IF the modules of a crate in `rust/`'s workspace import each other in a cycle, THEN CI shall fail.
- **E02-REQ-80 — One copy:** `airos-tui` and `airos-tui-io` shall define each helper once.
- **E02-REQ-81 — One test helper:** Each test helper that two crates under `rust/` use shall have one copy, in a crate that no program links.

Three situations of a real network, in both programs:

- **E02-REQ-82 — Every network:** Both programs shall search every IPv4 network of each of this computer's interfaces, except those of 127.0.0.0/8.
- **E02-REQ-83 — No IPv4:** IF this computer has no IPv4 address outside 127.0.0.0/8, THEN both programs shall say so and blame nothing else.
- **E02-REQ-84 — One slow web:** IF a request of the active search is not answered whole 15 s after its connection opened, THEN both programs shall give that request up.
- **E02-REQ-85 — Python's release:** WHEN the maintainer approves it, the Python 2.1.3 shall be on PyPI and be GitHub's latest release.
- **E02-REQ-86 — Both at once:** The push that brings 2.1.3 to `rust-port` shall bring the Rust's same behavior.
- **E02-REQ-87 — Compared:** `rust-port`'s checks in CI shall run both programs in the three situations.

## Story Coverage Matrix

| Story | Chunky Vertical Slice | Requirements Covered | Binding Invariants | OKRs Moved |
| --- | --- | --- | --- | --- |
| **1** | core-config passes gate and the catalog has its own crate | E02-REQ-01 to E02-REQ-16, E02-REQ-18 | INV-2, INV-3, INV-4, INV-7, INV-9 | — |
| **2** | core-debuglog, core-validation and device-network pass gate | E02-REQ-10, E02-REQ-12 to E02-REQ-16, E02-REQ-18, E02-REQ-19 | INV-2, INV-3, INV-4, INV-7 | — |
| **3** | device-limits and device-client pass gate and confirm the design | E02-REQ-10, E02-REQ-12 to E02-REQ-18 | INV-2, INV-3, INV-4, INV-7 | — |
| **4** | device-discovery passes gate with its I/O as a parameter | E02-REQ-10, E02-REQ-12 to E02-REQ-16, E02-REQ-18, E02-REQ-19 | INV-2, INV-3, INV-7 | — |
| **5** | airos-tui-io keeps the Data folder and the debug log as the Python does | E02-REQ-26 to E02-REQ-31 | INV-3, INV-4, INV-5, INV-7 | — |
| **6** | airos-tui-io asks an antenna's web as the Python does | E02-REQ-20 to E02-REQ-25, E02-REQ-30, E02-REQ-32 | INV-1, INV-3, INV-4, INV-7, INV-9 | — |
| **7** | airos-tui --discover lists the antennas that answer or announce themselves | E02-REQ-30, E02-REQ-31, E02-REQ-33 to E02-REQ-36, E02-REQ-40 to E02-REQ-49 | INV-1, INV-3, INV-4, INV-6, INV-7, INV-8, INV-9 | OKR-1 |
| **8** | The active search finds the antennas that stay silent | E02-REQ-20, E02-REQ-30, E02-REQ-37 to E02-REQ-40, E02-REQ-42, E02-REQ-49 | INV-1, INV-3, INV-4, INV-7, INV-8, INV-9 | — |
| **9** | A request that differs from the Python's fails CI | E02-REQ-50 to E02-REQ-54 | INV-1, INV-3 | — |
| **10** | The first 0.x is on GitHub | E02-REQ-55 to E02-REQ-65 | INV-3, INV-4, INV-6, INV-7 | OKR-1, OKR-4 |
| **11** | CI runs the whole proof of the Rust program | E02-REQ-66 to E02-REQ-75 | INV-1, INV-3, INV-4, INV-7 | — |
| **12** | airos-tui and airos-tui-io keep one copy of each thing | E02-REQ-76 to E02-REQ-81 | INV-1, INV-2, INV-3, INV-7 | — |
| **13** | The Python 2.1.3 searches every network of this computer | E02-REQ-82 to E02-REQ-85 | INV-3, INV-8, INV-9 | — |
| **14** | The Rust program searches as the Python 2.1.3 does | E02-REQ-82 to E02-REQ-84, E02-REQ-86, E02-REQ-87 | INV-1, INV-2, INV-3, INV-7, INV-8, INV-9 | — |

## Done when

- The first 0.x is a GitHub release with the tag `rust-v<version>`: static musl binaries of `airos-tui` and `airos-tui-simulator` for aarch64 and x86_64, with their checksums. `cargo install --git` installs both programs too, and nothing is on crates.io (AD-19, AD-45).
- `airos-tui --discover --target 127.0.0.1` lists the simulator's antenna.
- The journals of `--discover --active-scan` run by the Python and by the Rust version match in every case of `tests/compare_journals.py`, locally and in CI (AD-12, AD-43, INV-1).
- Ubiquiti discovery finds the simulator with `--target 127.0.0.1`, and CDP and LLDP hear its announcements inside a network namespace, with no traffic on the host's networks (AD-40, INV-3).
- `core-config`, `core-debuglog`, `core-validation`, `device-network`, `device-limits`, `device-client` and `device-discovery` pass `gate` of the released rust-anything 6.1.0, and what gate does not see has a test against the Python (AD-37, INV-2).
- `bench.py` on the released aarch64 binary measures Start (OKR-1, Passable under 50 ms) and Size (OKR-4, Passable 15 MB or less) and records them with the 0.x; a result below Passable does not hold this epic (OQ-1 decides at 3.0.0).
- `airos-tui-io` creates the Data folder and the backups folder with mode 0700 and its private files with mode 0600, in the Python's formats; every exchange it writes to `debug.log` goes through `core-debuglog`'s redaction; a panic hook writes `last-error.txt` with mode 0600 (INV-4, INV-5, AD-18).
- CI fails when both programs differ in a random search, runs every Rust test with Python 3.15.3, and builds the static binaries when the Rust code changes (story 11).
- `airos-tui` and `airos-tui-io` hold each helper once, with no module cycle, and the program does what it did (story 12).
- The Python 2.1.3, on PyPI, and the Rust program on `rust-port` find an antenna on an interface's second network, say when this computer has no IPv4 address, and end a search beside a web that never ends its answer (stories 13 and 14).

## Boundaries

- Non-goal: the interface, the connection screen, login and the antenna's own Device Discovery (E03).
- Non-goal: the Ubiquiti client and the firmware download (E08).
- Non-goal: a contract for the command line and `--json` with scripts.
- Non-goal: crates.io, before 3.0.0 (AD-45; E09).
- Non-goal: logging in, and the requests of each page (`AirOS`'s `login` and `connect`: E03, then each epic).
- Touch point: `airos-tui-simulator` and its `--journal` — every test of this epic runs against it; owner: epic-simulator-in-rust.
- Touch point: GitHub releases — the maintainer pushes the `rust-v<version>` tag and publishes the draft (AD-45).
- Touch point: `.github/workflows/publish.yml` — failed on every Rust release tag, as it checked it against the Python's `__version__`; since story 10 it builds nothing for a tag that does not start with `v` (E02-REQ-59); owner: this epic, with the musl release workflow (AD-20).
- Touch point: README.md — its install instructions gain the binary and `cargo install --git`; owner: this epic.
- Touch point: the seven modules of `airos_tui/` that this epic ports — each gains an `__all__`, only on `rust-port` (AD-37); owner: this epic.
- Touch point: the branch `main`, with the Python program and its releases on PyPI — story 13 works there; the maintainer approves its push and its release.
- Touch point: `tests/compare_programs.py`, `.github/workflows/tests.yml` and AGENTS.md — they gain the random comparison and the three situations; owner: this epic.
- Touch point: `rust/units/core-i18n/` and `airos-tui-sim` — they take the catalog from `airos-tui-catalog` (AD-35); owner: this epic.
- Touch point: `tests/test_neighbors_netns.py` and `tests/bench/bench.py` — they take the Rust program; owner: this epic.
- Touch point: docs/design.md — has the Data folder's files, which this epic keeps as they are (INV-5), and gains the names that the static binary does not resolve; owner: this epic.
- Touch point: epic-3-0-0-and-the-python-retired — turns the live tests into fixtures (AD-37) and decides what replaces the ARP case of `tests/test_neighbors_netns.py` (AD-40).
- Touch point: `airos-tui-io` (the `AirOS` client, the error enum, `Clock`, the Data folder), the journal comparison script and this epic's gated units — consumed by every later epic, first epic-read-only-connection.

## References

- parent — _bmad-output/initiative-rust-port/initiative-rust-port.md, sections OKRs, Capabilities, Invariants
- prd — _bmad-output/initiative-rust-port/prd-rust-port/prd-rust-port.md, section Epic map, E02
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections Consistency conventions, Capability map, Contract index (AD-10, AD-12, AD-13, AD-14, AD-16 to AD-20)
- architecture — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, sections Codebase grounding, Component and state flows, Invariants and decisions (AD-33 to AD-45)
- contract — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/contract.yaml (C8 to C15)
- contract — _bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/arch-epic-simulator-in-rust/contract.yaml (C1, C2)
- project rules — AGENTS.md
- retrospective — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/epic-binary-and-discovery-retrospective.md, sections Findings, Action items

## Notes

- Waits on epic-simulator-in-rust because: this epic tests against `airos-tui-simulator` and its journal, and inherits E01's AD-21 (rust-anything, since 2026-12-16 the released 6.1.0 with no patches), AD-23 (no `enable` committed), AD-30 (raw frames, to send) and AD-31 (jiff for local time). `record --sandbox` works on the uConsole with bubblewrap.
- Decision: 2026-12-17 — The first 0.x goes to GitHub only, with a `rust-v` tag, and nothing goes to crates.io before 3.0.0 (the maintainer; AD-45). The PRD says so since its 1.5.1 (2026-12-19).
- Decision: 2026-12-17 — Ubiquiti discovery is tested with `--target 127.0.0.1`: a broadcast does not reach the simulator (finding F36 of E01's retrospective).
- Decision: 2026-12-17 — E02's `arch-epic` settled every open question of this epic (its table "The epic's open questions, settled here"): the release profile, the messages for an old TLS, units that take `Config`, `core-config`'s budget, C8 to C15, how CDP and LLDP are received, and HTTPS in the tests.
- Decision: 2026-12-17 — No `prd-epic`: what `--discover` does is what the Python does, proved by gate, the live tests and the journals. No UX design: this epic has no screens.
- Decision: 2026-12-17 — The stories follow the build order of the `arch-epic`. Story 1 joins its steps 1 and 2: the ground has no result of its own, and `core-config` is the riskiest path. Every other unit stands on it, gate does not see `Config`, and its `size` needs the maintainer.
- Decision: 2026-12-17 — Step 3 is stories 2 to 4, step 4 is stories 5 and 6, and steps 5 and 6 are stories 7 to 9. The command line grows with each search, so stories 7 and 8 each end in a command that a person runs, and AD-40's suite needs the program.
- Decision: 2026-12-17 — The release is a story of its own (10): it fails for other reasons than the program, and the maintainer does part of it.
- Decision: 2026-12-17 — Story 5 waits only for story 2, so it can go beside 3 and 4, with which it shares no code; the others go in one lane. On the uConsole, long runs go one at a time.
- Decision: 2026-12-17 — The release workflow asks `airos-tui` for its version, and only that `airos-tui-simulator --help` ends with status 0 (the maintainer). AD-45 asks each binary for its version, and the simulator has no `--version` (C1; `airos_simulator/cli.py`).
- Decision: 2026-12-17 — The maintainer approved the ten stories, their order and their risks.
- Decision: 2026-12-19 — The maintainer accepted the epic with open items (retrospective) and asked for closing stories of its actions 2, 3 and 6 before E03. The ten finished stories stay as they are.
- Decision: 2026-12-19 — Story 11 (the proof) comes before 12 (the order of the code), which leans on its comparison, and 14 after 12, whose code it changes. Story 13 is on `main` and waits for nobody.
- Decision: 2026-12-19 — The retrospective's action 6 is two stories: the Python is released from `main` and the Rust is not released yet, so each one is proved by itself.
- Decision: 2026-12-19 — Outside these stories: where E03's code goes (action 1, Winston), the documents and the hand-offs (action 4, but for F22's list, which story 11 needs), the next release (action 5), and the two rules (action 7, the maintainer).
- Decision: 2026-12-19 — The maintainer approved the four closing stories, their order and their risks, and two calls: 15 s at most for one request of the active search, and the text for a computer with no IPv4 address (story 13's Notes).
