- source_plan: `_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/tickets/story-rust-anything-is-patched-and-the-rust-workspace-passes-ci-plan.md`
  summary: The spine's structural seed says the workspace excludes `units/*`, but cargo reads `exclude` as a path prefix, so `rust/Cargo.toml` excludes `units`; the spine should say so.
  evidence: with `units/*`, a crate in `units/u1/` failed with "current package believes it's in a workspace when it's not" (story 1.2's Implementation Notes); `arch-spine-rust-port.md`, Structural seed, line `Cargo.toml  members: airos-tui, crates/*; exclude: units/*`.
  resolved: 2026-12-17, E02's design — the spine's structural seed says `exclude: units`.
- source_plan: `_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/tickets/story-core-i18n-passes-gate-and-serves-the-catalog-plan.md`
  summary: The arch-epic's Context row "The catalog in a unit" says `include_str!` of `es.json` passes `runtime`; that holds only while no recorded value is a catalog text, so a re-record of `core-i18n` with real msgids as `N_` inputs fails `runtime`. The architect should say so.
  evidence: the first `gate` of `core-i18n` failed only `runtime` with 8 real msgids in `inputs.jsonl` (`rust/audit.jsonl`, line 1) and passed once they were replaced by made-up texts (line 2); `N_` returns its input, so each such case's value sits verbatim in the embedded file.
  resolved: 2026-12-17, E02's design — corrected in E01's design; E02's AD-35 takes the catalog out of the unit.
- source_plan: `_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/tickets/story-sim-data-passes-gate-airview-proved-by-fingerprints-plan.md`
  summary: The arch-epic's `sim-data` budget (1,427 lines from `data.py`'s 459 by `wc -l`), its estimate of about 810 lines and AD-25's "about 600 lines free" do not hold: `gate` counts `data.py` as 387 lines, so the budget is about 1,211, and the gated port takes 1,051 (1,208 before `#[rustfmt::skip]` on its tables), which leaves about 160 lines for helpers later stories add to `py.rs`. The architect should correct the numbers, and say how a story that needs more room proceeds.
  evidence: `gate`'s `size` on `rust/units/sim-data`: "1051 lines of Rust in 5 files for 387 lines of Python"; the budget formula 3×N+50 reproduces `core-i18n`'s 197 (N 49); the first passing run measured 1,208 (`rust/audit.jsonl`); `arch-epic-simulator-in-rust.md`, Context table row "`sim-data`'s `size` budget" and AD-25's Why.
  resolved: 2026-12-17, E02's design — the spine's AD-4 and E01's design have gate's own counts (1,211 and 1,127 lines); a unit that needs more asks the maintainer for a `[[size]]` (AD-34 is the first).
- source_plan: `_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/tickets/story-sim-data-passes-gate-airview-proved-by-fingerprints-plan.md`
  summary: `rust/RULES.md`'s Language rule ("Spanish only in the catalog") reads as forbidding the Spanish device texts `sim-data`'s tables copy from `data.py` (`PORTFW_OFF["es"]`, `PPPINFO_LABELS["es"]`), which the port must keep exactly; the spine's convention and `RULES.md` should name data copied from the original as outside that rule.
  evidence: review finding on story 1.4; `data.py:412` and `:451` hold those texts as the simulated device's answers, and the rule sits beside "Code, comments, documents and plans in English", about authored text.
  resolved: 2026-12-17, E02's design — the spine's convention and `rust/RULES.md` leave out a device's own texts.
- source_plan: `_bmad-output/initiative-rust-port/tickets/epic-simulator-in-rust/tickets/story-sim-data-passes-gate-airview-proved-by-fingerprints-plan.md`
  summary: AD-29 and C3/C4 route `BOARD` only as data without a server, but `tests/test_wireless.py:723-735` changes `S.BOARD[8]["radio.1.ieee_modes"]` while a simulator runs (dual band); with `AIROS_SIM=rust` that change would not reach the binary, and the case is not one of the seven `PYTHON_SIM_ONLY` ones. The architect should give it a route (for example a board override through `POST /__sim/state`) or a reasoned eighth Python-only case.
  evidence: second opinion in story 1.4's walkthrough (`walkthrough-sim-data/walkthrough-sim-data-log.md`, entry 2); `arch-epic-simulator-in-rust.md` AD-29's table row "`S.Device(...)` as test data; `cfg_text`, `BOARD`, `MAC`, the frames"; `contract.yaml:168`; `PPPOE_SESSION`'s change (`test_pppoe.py:162`) is inside the Python-only `S.Handler` case, so it needs nothing.
  resolved: 2026-12-15, story 12 — C3 gained a writable `board` field (each Rust `Device` has its own table) and the shim sends what a test changed in `S.BOARD`; the maintainer approved it at the plan's checkpoint.

## Deferred from: code review of story-sim-data-passes-gate-airview-proved-by-fingerprints-plan (2026-12-14)

- `tables::cc` (the port of `_cc`) reads an int beyond `i64` as 0, so a native `_cc(...) or 484` at `web8.py:85` would answer `484` and Mexico's `rd` where Python keeps the big int (in "ccode") and gives `[]`; a restored backup with a 20-digit `radio.countrycode` reaches it, since `upload_backup`/`apply_backup` do not validate it. Reason: the big int's digits in "ccode" belong with story 6's JSON answers (note on story 6).

## Deferred from: code review of story-sim-cfgfile-and-sim-frames-pass-gate-on-top-of-sim-data-plan (2026-12-14)

- rust-anything's generated Python wrapper raises a port's `Err("struct.error: …")` as `struct.error` only when `struct` is already in `sys.modules`; `diff`'s driver never imports it, so the class came out as `ValueError`. `rust/units/sim-frames/python/airos_tui_sim_frames/__init__.py` imports `struct` by hand (commented); `refresh` would drop the line, and CI's `diff` would then fail on 20 cases. Reason: the maintainer kept the hand edit (story 1.5's review, option c) rather than a third patch by AD-21's route; the bug goes into the upstream report, sent only with the maintainer's yes.
  resolved: 2026-12-16, story 16 — the port of `sim-frames` (`src/port/frames.rs`, `struct_error`) loads `struct` itself when it is built as a Python module, so `refresh` has nothing to drop; 6.1.0's bindings still look the class up only in `sys.modules`; that bug has not been reported upstream.

## Deferred from: code review of story-airos-tui-simulator-serves-airos-8-login-configuration-and-t-plan (2026-12-14)

- `airos-tui-simulator` reads its raw arguments with lexopt but parses them with a clone of argparse (`rust/crates/airos-tui-sim/src/argparse.rs`), and reads request heads with its own code rather than httparse. AD-16 ("command lines with lexopt", against two argument parsers) and the arch-epic's Stack row for httparse should say so: C1 binds the simulator to argparse's behavior and layout (abbreviations, error order, help), which lexopt's tokenizer and httparse's strictness did not reproduce, while the `airos-tui` binary (E02) has no such contract and can use lexopt as designed. Reason: the maintainer accepted it (story 1.6's review, option a).
  resolved: 2026-12-17, E02's design — AD-16 and the Stack tables say so; `airos-tui` parses with lexopt (AD-44).

## Deferred from: code review of story-airos-tui-simulator-serves-airos-8-live-and-network-pages-plan (2026-12-14)

- `rust/crates/airos-tui-sim/src/pytext.rs` holds its own `str.isdigit` (a Unicode 17 digit table and `py_isdigit`), since `rust/RULES.md`'s Text rule sends `isdigit` through `core-config`'s helpers and that unit does not exist until E02. Reason: when E02 builds `core-config`, it moves this helper there (or reuses `sim-data`'s digit table) so the two crates do not hold two copies.
  resolved: 2026-12-17, E02's design — it stays in the simulator (AD-19): the program only needs `is_digits`, which is ASCII.

## Deferred from: code review of story-the-four-units-pass-gate-on-rust-anything-6-1-0-plan (2026-12-16)

- rust-anything 6.1.0's bindings look an error's class up only in `sys.modules`: when a port raises a class of a standard-library module that is not loaded (`Err("struct.error: …")`), Python gets `ValueError`, and `diff` counts a difference. The next unit that raises such a class needs what `struct_error` does in `rust/units/sim-frames/src/port/frames.rs`: load the module where the error is made, only with `python-module`. Reason: the bug is rust-anything's, and it is reported upstream only with the maintainer's yes.
  reported: 2026-12-16, with the maintainer's yes — erkamyaman/rust-anything#2573. 6.2.0's source has the same lookup. Once a release fixes it and the units are refreshed on it, `struct_error`'s block can go.
- E02's epic file (`tickets/epic-binary-and-discovery/epic-binary-and-discovery.md`) still says that it inherits "AD-21 (patched rust-anything)"; since 2026-12-16 it is the released 6.1.0, with no patches (AD-21's note). Reason: a ticket is the product owner's to correct.

## Deferred from: code review of story-core-config-passes-gate-and-the-catalog-has-its-own-crate-plan (2026-12-17)

- source_plan: `_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/tickets/story-core-config-passes-gate-and-the-catalog-has-its-own-crate-plan.md`
  summary: `sim-data`'s `float_repr` writes another last digit than Python when two shortest texts are as near to the float; `core-config`'s does it right and can be copied.
  evidence: run: `-1149636667324797.25` is `-1.1496366673247973e15` for Rust's `{:e}`, which `float_repr` reads, and `-1149636667324797.2` for Python 3.15.3. `airos-tui-sim` writes times and numbers with it (`tools.rs`, `argparse.rs`). It was there before this story, which must not change the simulator.
- source_plan: `_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/tickets/story-core-config-passes-gate-and-the-catalog-has-its-own-crate-plan.md`
  summary: `tests/test_layers.py` checks `__all__` in the seven modules of E02's C15 only; the epics that port more units (E03, E05) should add their contracts, or the check should read the units from `rust/units/*/rust-anything.json`.
  evidence: `bridge` leaves out a `_name` that `__all__` lacks with no message (AD-37), and the test's list comes from `contract.yaml` of E02, with exactly seven modules.

## Deferred from: code review of story-core-debuglog-core-validation-and-device-network-pass-gate-plan (2026-12-17)

- source_plan: `_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/tickets/story-core-debuglog-core-validation-and-device-network-pass-gate-plan.md`
  summary: `rust/RULES.md`'s Regexes line, and the spine's convention, should say that a unit's patterns go through `core-config`'s `Pattern`, which makes `\d`, `\s` and `\w` Python's (the `regex` crate's `\w` lacks `No` and Unicode 17's letters and takes combining marks; under `(?i)` it takes U+0345; Python's `i` under IGNORECASE also takes `İ` and `ı`), and that `\D`, `\S`, `\W` and `\b` are not rewritten yet.
  evidence: run over every code point in story 2.2; `Pattern` in `rust/units/core-config/src/port/py.rs`. Deferred because the fix edits a rules file that every porting prompt reads. The same rule should say that a msgid that the Python writes in pieces is ported as a `concat!` of the same pieces, or gate's `literals` refuses it (story 2.2: 8 of `network.py`'s 10).
  resolved: 2026-12-18, the maintainer's yes — in `rust/RULES.md` and the spine's conventions, the Regexes rule names `Pattern` and says how to write `\S`, `\D`, `\W`, `\b` and IGNORECASE, tried over every code point against Python 3.15.3; the Messages rule has the `concat!`.

## Deferred from: code review of story-device-limits-and-device-client-pass-gate-and-confirm-the-de-plan (2026-12-18)

- source_plan: `_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/tickets/story-device-limits-and-device-client-pass-gate-and-confirm-the-de-plan.md`
  summary: `rust/RULES.md` should say that gate's `literals` reads the literals of every path dependency, gated ones too (only `size` leaves a gated one out), so a unit's domain keeps out the recorded values that its dependencies write and its own module only imports; and that a Python `\b` before a word char is written, without lookbehind, as a class with `Pattern`'s `\w` (`[^>\w]id=`), as `device-client`'s `REALNAME` does.
  evidence: run in story 2.3's scratch clone: `device-limits` failed `literals` on six values (`sshd.port`, `telnetd.port`, `httpd.https.port` from `core-validation`'s `SERVICE_PORTS`, `netconf.1.ip` and one more from `net_problems`, `255.255.255.0` in one of `core-validation`'s msgids) with all four dependencies gated, and passed once its domain left them out. Deferred because the fix edits a rules file that every porting prompt reads.
  resolved: 2026-12-18, the maintainer's yes — in `rust/RULES.md` and the spine's conventions, the rule "Configurations in recordings" says what a unit's domain leaves out, and the Regexes rule how to write a `\b`.

## Deferred from: code review of story-airos-tui-io-keeps-the-data-folder-and-the-debug-log-as-the-plan (2026-12-18)

- source_plan: `_bmad-output/initiative-rust-port/tickets/epic-binary-and-discovery/tickets/story-airos-tui-io-keeps-the-data-folder-and-the-debug-log-as-the-plan.md`
  summary: `rust/RULES.md`'s Errors line, and the spine's convention "Errors", should name the fifth variant of `airos-tui-io`'s error enum, `Bug { class, message }`, which a unit's error of a class that C10 does not name becomes.
  evidence: `contract.yaml`'s C10 and `rust/crates/airos-tui-io/src/error.rs` have it since story 2.5, and both texts still list `AirOSError`, `AuthError`, `SetupRefused` and I/O errors only. Deferred because the fix edits a rules file that every porting prompt reads.
  resolved: 2026-12-18, the maintainer's yes — in `rust/RULES.md` and the spine's conventions, the Errors rule names `Bug`.

## Deferred from: code review of story-the-ground-of-e03-s-code (2026-12-20)

- source_plan: `_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-the-ground-of-e03-s-code-plan.md`
  summary: `rust/RULES.md`'s "What gate does not see" should say that a module that an epic's contract lists has its `__all__` before its unit exists, and that no other module of the program has one, as `tests/test_layers.py`'s `unlisted()` now checks.
  evidence: Story 3.1 gives the eleven modules of E03 their `__all__` with no unit yet, and adds the reverse check; the rule still reads "Each module of the program that has a unit has an `__all__`", true but incomplete. Deferred because the fix edits a rules file that every porting prompt reads.
  resolved: 2026-12-20, the maintainer's yes — in `rust/RULES.md` and the spine's conventions, the rule "What gate does not see" says that each module that an epic's contract lists has its `__all__` before its unit, and that no other has one.

- source_plan: `_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-the-interface-s-ground-draws-every-screen-s-parts-plan.md`
  summary: `ui::text::wrap` gives a bullet's or a "label   value" line's next lines no hanging indent, as the Python's `wrap_lines` (`airos_tui/screens/ui.py`) does; decide it with the first section whose help text has bullets (stories 11 to 15).
  evidence: `rust/airos-tui/src/ui/text.rs` `wrap_line` wraps between words only (E03-REQ-78.6); no help text exists in story 2, as each comes with its section.

- source_plan: `_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-the-interface-s-ground-draws-every-screen-s-parts-plan.md`
  summary: The meter fills `round((done / of) * width)` half away from zero; the Python's `_bar` (`airos_tui/device/tools.py:87`) fills `round(percent * width / 100)` half to even, one column apart in 6 pairs of percent and width; decide it with Alignment (story 14).
  evidence: `rust/airos-tui/src/ui/meter.rs`; the edge-case lens counted the pairs with python3 for percent 0 to 100 and width 1 to 120.

- source_plan: `_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-the-interface-s-ground-draws-every-screen-s-parts-plan.md`
  summary: `rust/RULES.md`'s "Data folder" rule lists the files that `airos-tui-io` opens 0600 and does not name `settings.json`, which story 3.2 writes through `private_file` (INV-4, AD-55).
  evidence: `rust/RULES.md:20`; `rust/crates/airos-tui-io/src/settings.rs` `remember_colors`.

## Deferred from: code review of story-device-wireless-and-device-netmode-pass-gate (2026-12-22)

- source_plan: `_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-device-wireless-and-device-netmode-pass-gate-plan.md`
  summary: The parts that the live tests of `device-netmode` and `device-wireless` write twice (`codes`, `watched`, `pairs`, `items`, `Live` and the script of the whole configurations) should move to `airos-tui-testing` when story 6 needs them a third time.
  evidence: `rust/units/device-netmode/tests/netmode.rs` and `rust/units/device-wireless/tests/wireless.rs`; `rust/RULES.md`, Tests. Deferred because a change of that crate has the ten units that take it gated again.
  resolved: 2026-12-24, story 6 — they are in `airos-tui-testing`, which the live tests of the units take, and the fourteen units that use that crate were gated again.

- source_plan: `_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-device-wireless-and-device-netmode-pass-gate-plan.md`
  summary: The units gated before story 3.4 that give the user a text (`core-config`, `core-validation`, `device-client`, `device-discovery`, `device-firmware`, `device-limits`, `device-network`, `device-system`) compare it with the Python in English only, where a `tr()` that is lost changes nothing.
  evidence: of the units' tests, only `core-i18n`'s call `set_language`; `rust/airos-tui/tests/catalog.rs` sees that each literal of `tr(` and `n_(` has its Spanish, not a call that is missing.

## Deferred from: code review of story-device-graphs-device-airview-and-device-tools-pass-gate-with (2026-12-23)

- source_plan: `_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-device-graphs-device-airview-and-device-tools-pass-gate-with-plan.md`
  summary: Python's `float(v)` should go to `core-config` the next time that unit changes: `device-graphs`, `device-tools` and `device-limits` (`regdomain.rs`) have it whole, each with its own errors, and `device-airview` its ints.
  evidence: `rust/units/device-graphs/src/port/sum.rs` and `rust/units/device-tools/src/port/value.rs`, `float`; `rust/units/device-airview/src/port/num.rs`, `int_to_float`; AD-48's third place. Left so by the maintainer on 2026-12-23, as `core-config` does not change in stories 3 to 5: every unit that takes it would be gated again.

- source_plan: `_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-device-graphs-device-airview-and-device-tools-pass-gate-with-plan.md`
  summary: The parts of the live tests that story 6 moves to `airos-tui-testing` are now in four files: `device-graphs` and `device-airview` also have `watched`, `missed` and `Live`, and between them `given`, `number`, `places` and `kinds`.
  evidence: `rust/units/device-graphs/tests/graphs.rs` and `rust/units/device-airview/tests/airview.rs`, beside the two files of the entry of 2026-12-22; `rust/RULES.md`, Tests.
  resolved: 2026-12-24, story 6 — they are in `airos-tui-testing`, which the live tests of the units take, and the fourteen units that use that crate were gated again.

## Deferred from: code review of story-the-client-logs-in-reads-and-runs-the-web-s-tools-as-the-pyt (2026-12-25)

- source_plan: `_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-the-client-logs-in-reads-and-runs-the-web-s-tools-as-the-pyt-plan.md`
  summary: E04 and E08 need `AirOS` to change its user, its firmware and its flavor once it is shared: today `set_user` and `connect` take `&mut self`, and `username`, `fw`, `fw_major` and `flavor` are plain fields.
  evidence: the Python changes them after connecting (`airos_tui/screens/apply.py:579`, `screens/system.py:892`, `screens/firmware.py:403`), and `device_limits` keeps an `Arc` of the client, so `Arc::get_mut` fails from then on. AD-49 puts behind a lock only the web session and, from E04, the address.

## Deferred from: code review of story-a-session-connects-as-the-python-does-asking-through-a-promp (2026-12-25)

- source_plan: `_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-a-session-connects-as-the-python-does-asking-through-a-promp-plan.md`
  summary: The interface is not told that a decision's time limit passed: its box stays until the next event, and a button pressed then does nothing.
  evidence: `rust/crates/airos-tui-flows/src/channel.rs`, `Question::Decide` and `Reply::give`; C19 has no event that closes a question. No decision of E03 has a limit; E04's test box is the first one that has it (C17).

## Deferred from: code review of story-the-user-connects-from-the-list-and-reads-status-live (2026-12-28)

- source_plan: `_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-the-user-connects-from-the-list-and-reads-status-live-plan.md`
  summary: "↓ {count} more lines" has no singular: a list, a page or a notice with one line out of sight says "↓ 1 more lines" ("↓ 1 líneas más").
  evidence: `rust/airos-tui/src/ui/scroll.rs`, `more`, of story 9, which `list.rs`, `page.rs` and `notice.rs` draw with `Window::below()`, 1 or more. Status never has it: its mark takes a row, so two lines or more are after it.

## Deferred from: build of story-the-connection-list-searches-the-network (2026-12-29)

- source_plan: `_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-the-connection-list-searches-the-network-plan.md`
  summary: The e2e group `small` fails on a computer that has no IPv4 address at that moment.
  evidence: `tests/e2e/e2e_screens.py empty` opens the Python's discovery screen with this computer's own addresses, and `scenario_small` waits for the long text of a search with nobody; with no address the screen says `NO_IPV4`, which fits. Seen on 2026-12-29, as the Wi-Fi went away before the battery; with it back, the group passes.

## Deferred from: build of story-alignment-and-airview-complete-uj-1 (2027-01-01)

- source_plan: `_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-alignment-and-airview-complete-uj-1-plan.md`
  summary: With airView open, the program's peak resident memory is over OKR-2's Passable band, 15 MB. Story 16 grades it, with `bench.py` on the released binary.
  evidence: Measured on 2027-01-01 on the uConsole, in an optimized build for glibc, on the simulator: VmHWM is 6.4 MB in Status and Alignment, 15.6 MB a few seconds after airView opens, and 16.6 MB after 4 minutes in its views. With `MALLOC_ARENA_MAX=1`, 15.2 MB against 16.2 in the same short run, so the allocator is a small part. Not looked into: the JSON of a spectrum as a tree of values, the session that is copied for each spectrum, and its four views drawn before it is given. The released binary links musl, whose figure may be another one.
