---
id: 6
type: story
title: "device-services, device-status and device-stations pass gate"
parent: epic-read-only-connection
covers: [E03-REQ-07, E03-REQ-08, E03-REQ-09, E03-REQ-15, E03-REQ-16, E03-REQ-17, E03-REQ-19, E03-REQ-20, E03-REQ-26, E03-REQ-27]
invariants: [INV-2, INV-3, INV-4, INV-7, INV-9]
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, rust/RULES.md, rust/unit.sh, airos_tui/device/services.py, airos_tui/device/status.py, airos_tui/device/stations.py]
after: [4, 5]
refined: true
hitl: false
risk: high
---

# device-services, device-status and device-stations pass gate

## Description

The last three of the eleven units pass gate: the Services page's model, Status's rows and the stations' rows. Gate sees all but three functions, which copy or change a configuration, and it compares texts in English only. Live tests prove both against the Python. Story 8's `Session` reads the status through these units, and stories 11 and 13 draw their rows.

## Requirements

The three units:

- **E03-REQ-15 — Gated units:** Each of `device-services`, `device-status` and `device-stations` shall pass `rust-anything gate` locally, recorded in `rust/audit.jsonl` (INV-2).
- **E03-REQ-15.10 — Every line:** The recordings of the three units shall run every line of the exports that cross, but those that the plan explains.
- **E03-REQ-15.11 — Texts compared:** The builder shall record the three units with `--messages` (AD-5).
- **E03-REQ-15.12 — Another kind:** IF a field is missing or holds a value of another kind, THEN the port shall give the Python's answer or the Python's error.
- **E03-REQ-15.13 — The same distance:** `distance_between` shall give the Python's float to its last digit.
- **E03-REQ-15.14 — Both languages:** The live tests shall compare in Spanish every text that the three units give (INV-9).
- **E03-REQ-16 — Over the budget:** IF a unit's port exceeds its `size` budget, THEN the builder shall stop and ask the maintainer.
- **E03-REQ-26 — No I/O in a unit:** The Rust port of each of the three units shall open no socket, file or process.
- **E03-REQ-26.6 — A scratch Data folder:** The builder shall record the three units with `XDG_DATA_HOME` in a scratch folder (AD-8).

Rows that a screen can group:

- **E03-REQ-15.15 — Rows as data:** `device-status` and `device-stations` shall give other crates the rows of Status and of each station, group by group, from the status itself.
- **E03-REQ-15.16 — A name for each row:** Each of those rows, but a connected device's and an address's, shall carry a name that stays the same in every language.

What writes a configuration:

- **E03-REQ-20 — Configurations given back:** Each function kept out of the recording because it gives, copies or changes a `Config` shall have a test that compares it with the Python.
- **E03-REQ-20.6 — The three:** The builder shall keep out of the recordings only `network_back`, `plan_discovery` and `plan_ssh_keys`.
- **E03-REQ-20.7 — Every line of them:** The live tests shall run every Python line that only those three reach.
- **E03-REQ-20.8 — Keys in order:** Each live test of those three shall compare every key, its value and the order of the keys.
- **E03-REQ-20.9 — Whole configurations:** The live tests of those three shall use whole configurations of both webs, besides random ones.

The recordings:

- **E03-REQ-17 — Configurations recorded:** The recordings of `device-services` and `device-status` shall hold their configurations from a `domain`, never from `--from-tests`.
- **E03-REQ-17.9 — Right answers:** Those recordings shall hold, for each export that takes a `Config`, an answer that only a key of that configuration gives.
- **E03-REQ-17.10 — Something left to try:** The `domain` of each unit shall leave out some values of its parameters, for gate's held-out step.
- **E03-REQ-17.11 — Made up:** The recordings shall hold only made-up names, addresses, coordinates, keys and configurations (INV-4).

What else gate does not see:

- **E03-REQ-19 — What the bridge drops:** The plan shall list every name of the three modules that `bridge` left out.
- **E03-REQ-19.4 — Constants compared:** A live test shall compare each public constant of the three modules, and `_DMZ_SERVICES`, with the port's.
- **E03-REQ-27 — No Python, no pass:** IF `python3` is missing, THEN each test that compares with the Python shall fail.

One copy of what is shared:

- **E03-REQ-07 — Where a helper goes:** The builder shall put each helper of Python in the first place of AD-48's order that serves.
- **E03-REQ-07.1 — `html.unescape`:** `device-services` shall take `html.unescape` from `device-client`, with no copy of its own.
- **E03-REQ-08 — No place left:** IF none of AD-48's four places serves, THEN the builder shall stop and ask the maintainer to sign a `[[size]]` decision.
- **E03-REQ-09 — Helpers compared:** Each helper of Python that this story ports shall have a test in its unit that compares it with CPython.
- **E03-REQ-27.1 — Shared test code:** `airos-tui-testing` shall hold the only copy of the live tests' parts that two units or more share.
- **E03-REQ-27.2 — Gated again:** The builder shall gate again each unit that takes `airos-tui-testing`.

## Invariants & Boundaries

- Binding invariants: `INV-2` (done at the gate), `INV-3` (no traffic to real devices), `INV-4` (no secrets in files), `INV-7` (what the compiler checks), `INV-9` (two languages).
- Must not change: `services.py`, `status.py`, `stations.py` and the rest of the Python program; the port and the recording of each unit already gated.
- Out: the reads of the status and of the configuration (story 7); the `Session` (story 8); the Status and Stations screens, with their meters and new texts (stories 11 and 13); the Services page (E07); a call to these units from `airos-tui`.

## Verification

| Case / ID | Input / Condition | Expected Observable Output | Check Method |
| --- | --- | --- | --- |
| E03-REQ-15, E03-REQ-27.2 | `rust/audit.jsonl` | The gates of the three units, and of the thirteen that take `airos-tui-testing`, passed on the last code | Review |
| E03-REQ-15.10 | The lines that `record` says it ran | All those of the exports that cross, or the rest explained one by one in the plan | Review |
| E03-REQ-15.10 | `dmz_mgmt_exceptions`: no DMZ; a DMZ off, without its exceptions, on another interface, and as an entry other than the first; each service on, off and missing; an empty port; a WAN by PPPoE; more old entries than new ones, up to 11, and fewer | The Python's changes, deletions among them | Gate |
| E03-REQ-15.10 | `service_port_problem`: 50841, 53762 and 61780; the port of each other service, on and off; `22:23`, `0x16`, `+22`, 0, 65535 and 65536 | The Python's message, or none | Gate |
| E03-REQ-15.10 | UISP keys of 54 and 55 characters, with characters outside ASCII and outside 16 bits; with `&amp;`, a name without `;` and a number | The Python's message and shown text | Gate |
| E03-REQ-15.10 | `format_status`: airOS 8, airOS 6 and none; both modes, PtP and PtMP; 0, 1, 2, 40 and 41 stations; the wireless off; with GPS and without; the clock synced, not synced, off and unknown | The Python's text | Gate |
| E03-REQ-15.10 | Distances: 100000, under 300 m, just under and over the limit of each channel width; coordinates of the GPS, of the configuration and at 0; near the measured distance, much farther and much nearer; a difference between 17 % of one distance and of the other; PtMP with a fixed frame, with a flexible one and with neither | The Python's rows, with its `⚠` | Gate |
| E03-REQ-15.10 | `station_rows`: an earlier read missing, without that station, with `None`, and with larger counters; 0, negative and no seconds | The Python's rows | Gate |
| E03-REQ-15.10 | `plan_watchdog` with an interval of 0, empty and `None`; `lldp_offered` with `v8.5.7`, `v8.6`, `v8.10.1`, `v9.0` and no version | The Python's keys and answer | Gate |
| E03-REQ-15.10 | Exact limits: 999, 1000, 10000, 100000 and 999500 bytes; a service of 299999 s out of 300000, and the same time at both ends; a link score of 0, 100 and 102.5; -1, 86399 and 86400 s | The Python's text | Gate |
| E03-REQ-15.10 | A signal of 0; `ath0` with `enabled` at 0, and a second `ath0` that is off; UISP connected with a time of 0, `-` and none | The Python's text | Gate |
| E03-REQ-15.11 | `rust-anything.json` or the recording of each unit | It compares the texts of the errors | Review |
| E03-REQ-15.12 | Fields of the status, of a station, of its `remote` and of an interface with `null`, a bool, a text, a number, a list and an object; the settings of each `plan_` function without one field | The Python's answer, or its error's class and text | Gate |
| E03-REQ-15.13 | 100,000 pairs of coordinates up to 60 km apart | The same float from both, bit by bit | Live test |
| E03-REQ-15.14 | The recorded inputs of each export that gives a text, and the real status, with the Spanish catalog installed, in a test binary of its own; `station_text` on what `station_rows` gives in Spanish | The Python's text in Spanish | Live test |
| E03-REQ-15.14 | The texts that the Python passes to `tr()` in that test | Every one that the three modules write, or the rest explained one by one in the plan | Review |
| E03-REQ-15.15 | A test outside `src/` that joins the rows itself, from the recorded statuses and the real one | The texts of `format_status` and, for each station, of `station_text` | `cargo test` |
| E03-REQ-15.16 | The names of the rows of those statuses, each read anew in English and in Spanish, some with both warnings of the distance | The same names in the same order, none twice in a group | `cargo test` |
| E03-REQ-16 | The `size` lines | At most 3 times the module's lines plus 50 | Gate |
| E03-REQ-20.6 | `js_only` in each `rust-anything.json` | The three in `device-services`, each with its reason; none in the other two | Review |
| E03-REQ-20, E03-REQ-20.8 | `network_back`, on both webs and with none: a change in each of the six services, in another key and in none; bridge and router; with a DMZ, without one, and with one only in the original, whose mode was changed | The Python's configuration, in its order | Live test |
| E03-REQ-20, E03-REQ-20.8 | `plan_discovery`: discovery and CDP on and off, on both webs and with none, with a DMZ and without | The Python's changes, deletions among them | Live test |
| E03-REQ-20, E03-REQ-20.8 | `plan_ssh_keys`: keys added, removed, put in another order, turned off, and more than ten; one without type, comment or `on`; old ones numbered with gaps | The Python's changes, in its order, `sshd.auth.key.10` before `sshd.auth.key.2` | Live test |
| E03-REQ-20 | `plan_ssh_keys` with a key that has no `value` | The Python's error: its class and text | Live test |
| E03-REQ-20.7 | The Python lines that the live tests run, measured once | All those that only the three reach | Review |
| E03-REQ-20.9 | The simulator's configurations of both webs, and the real one of airOS 8 | The same answers from both | Live test |
| E03-REQ-17, E03-REQ-17.9 | The recorded cases of each export that takes a `Config` | No `$object`; each has an answer other than its default | `cargo test` |
| E03-REQ-17.10 | gate's held-out step | It tries inputs that the recording does not have, and passes | Gate |
| E03-REQ-17.11 | The `domain` scripts, and the values that the live tests write | Every value is made up, but the two fixtures of Notes | Review |
| E03-REQ-19 | The modules' names beside each `rust-anything.json` | Exports plus the plan's list make each whole module | Review |
| E03-REQ-19.4 | The 15 constants, `LLDP_TRUE`, `PPPOE_ERRORS` and `WIRELESS_MODES` among them | Equal to the Python's, in its order where it has one | Live test |
| E03-REQ-26 | `src/port.rs` and `src/port/` of the three units | Nothing opens a socket, a file or a process | Review |
| E03-REQ-26.6 | The real Data folder before and after recording | Untouched | CLI |
| E03-REQ-27 | The live tests with no `python3` in `PATH` | They fail | `cargo test` |
| E03-REQ-27.1 | The `tests/` of every unit | No part that two units need is written twice; none of `airos-tui-testing` is written again | Review |
| E03-REQ-07.1 | `rust/units/`, searched for the helper and its table | The copy of `device-client` alone | Review |
| E03-REQ-07 to E03-REQ-09 | The plan's list of new helpers | Each has its place in AD-48's order and its test against CPython | Review |
| Must not change | `git diff` of the story's commit | Nothing in `airos_tui/`; of another unit, only its tests, `Cargo.toml` and `Cargo.lock` | CLI |

Verify: `sh rust/unit.sh <unit> build diff gate` passes on the three units and on each one gated again; the three functions and every text in Spanish match the Python in live tests; and CI is green.

## References

- parent — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/epic-read-only-connection.md, sections Requirements (E03-REQ-07 to E03-REQ-09, E03-REQ-15 to E03-REQ-17, E03-REQ-19, E03-REQ-20, E03-REQ-26, E03-REQ-27), Notes
- architecture — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, sections Codebase grounding (The eleven units), AD-48
- contract — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, section unit_seam (C15)
- architecture — _bmad-output/initiative-rust-port/arch-spine-rust-port/arch-spine-rust-port.md, sections AD-5, AD-8, AD-9
- architecture — _bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/arch-epic-binary-and-discovery/arch-epic-binary-and-discovery.md, sections AD-36, AD-37
- ux — _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, sections Status, Stations
- port rules — rust/RULES.md, Helpers of Python, Configurations in recordings, Gated again, What gate does not see
- deferred work — _bmad-output/initiative-rust-port/deferred-work.md, the code reviews of stories 4 and 5

## Notes

- Decision: 2026-12-23 (the maintainer) — High risk, with an extra check: a fault planted in each of the three functions, and a lost `tr()` in each unit. All together pass `diff`; each one alone fails a live test. What the three write reaches an antenna in E06 (Network) and E07 (Services), and a wrong one can close its web or its SSH.
- Decision: 2026-12-23 (the maintainer) — This story moves the shared parts of the live tests to `airos-tui-testing`, as the review of story 4 left for it, and gates again the thirteen units that take that crate.
- Decision: 2026-12-23 (the maintainer) — `device-services` depends on `device-client` for `html.unescape`, though the Python's module does not import it: a fifth place that AD-48 does not have, with no circle. `core-config` has 29 lines left, and the helper takes 369 as gate counts them.
- Tried on a throwaway copy, with a first domain. `bridge` leaves out nothing by itself; the three need a `--keep`, as a plain `dict` has no `set` or `delete`. The recordings ran 290 of the 309 lines of `services.py`, 18 of the others being the three's, and every line of `status.py` (425) and of `stations.py` (97). `status.py` needs a few fields of another kind for that.
- `coordinates` and `format_status` take a `Config` that `bridge` gives with no type, and read only two keys of it.
- `device-services` built with `device-client` as a dependency gave the Python's `unms_key_shown` in 200 of 200 cases.
- Python's `x ** 2` calls the C library's `pow`. `x * x` and `powf(2.0)`, which the compiler turns into it, give another last digit in 88 of 300,000 distances; `pow` with an exponent that the compiler does not see gives none. A recording of 200 cases would seldom show it.
- The distances recorded on the uConsole are compared in CI on x86-64 and on ARM, with each one's C library. If one differs, the builder asks the maintainer: a `--float-tolerance` would loosen gate for the whole unit. No test compares musl's, which the releases link; its last digit cannot show but at the edge of a tenth of a kilometer or of a mile.
- The new Status screen does not follow the Python's groups: it takes `CINR`, "Noise floor", "Capacity ↓/↑" and "Distance" out of "── Wireless ──" (EXPERIENCE.md, Status). So the rows need a name, and stories 11 and 13 should not have to change a gated unit.
- Rows that need care: the two warnings of the distance have an empty label and can come together; "Date (Synced)" and "{port} Speed" are composed; the first group has no heading; "The other end" can be a heading with no rows; labels are padded to 21 and a space, to 22, and in `station_text` to the longest.
- A row of `station_rows` brings its panel already translated, so no name comes from it: drawn in Spanish, the real station's English row gives 40 lines, not 35.
- `station_text` leaves out a row of the panel whose label is already shown, and compares the labels once translated. Today both languages leave out the same ones.
- `airos-tui-testing` depends on no unit. What takes a `Config` in those tests (`pairs`, `items`) needs its pairs instead, or stays in its unit.
- The last gates of those thirteen took 1 to 5 minutes each on the uConsole, `build` and `diff` included. An assertion that leaves a unit's `tests/` reads there as a test removed: that gate is run by hand, with `--accept-missing-baseline` and the reason, as in E02's story 12.
- Decision: 2026-12-23 (the maintainer) — Python's `float(v)` stays written in the units that need it until `core-config` changes for another reason. `device-limits` has one too, and each copy has its own errors.
- Numbers past 64 bits stay out of the recordings. The difference that story 5 accepted covers the graphs and airView alone: a new one needs the maintainer's yes.
- The fixtures, read at run time as no unit includes a file from outside its crate: tests/fixtures/real/airos8.7.25-litebeam5ac-ap-ptp.status.json and tests/fixtures/real/airos8.7.14-nanostation5ac-sta.cfg.
