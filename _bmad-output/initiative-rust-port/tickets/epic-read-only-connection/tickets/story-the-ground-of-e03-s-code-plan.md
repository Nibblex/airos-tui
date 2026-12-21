---
title: "The ground of E03's code"
type: feature
ticket: '1'
created: '2026-12-20'
status: done
baseline_revision: '481788b0ba961ecfd378f6cce44419000f58ed01'
route: full
route_source: auto
risk: medium
review: quick
review_source: pinned
lenses_ran: [quick]
review_loop_iteration: 2
context:
  - _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md
  - _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml
  - rust/airos-tui/tests/modules.rs
  - tests/test_layers.py
  - rust/RULES.md
  - rust/clippy.toml
  - rust/crates/airos-tui-io/src/active.rs
  - rust/crates/airos-tui-io/src/discovery.rs
  - rust/crates/airos-tui-io/src/neighbors.rs
  - rust/crates/airos-tui-io/src/clock.rs
  - rust/airos-tui/src/interrupt.rs
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E03-REQ-01, E03-REQ-02, E03-REQ-03, E03-REQ-04, E03-REQ-05, E03-REQ-06, E03-REQ-07, E03-REQ-08, E03-REQ-09, E03-REQ-10, E03-REQ-11, E03-REQ-12, E03-REQ-13, E03-REQ-14; INV-3, INV-7

**Problem:** E03's later stories add subfolders (`airos/`, `ui/`), a crate and eleven units, but `modules.rs` refuses any subfolder and checks neither the 600 lines nor `ui/`'s imports; the eleven modules have no `__all__`, so `bridge` would drop their `_names`; and only the active search takes a `Clock`, none reports progress.

**Approach:** Teach `modules.rs` modules named by path, with AD-47's checks for `airos-tui`, `airos-tui-io` and `airos-tui-flows` (absent until story 8); write AD-47 and AD-48 in `RULES.md`; give the eleven modules their `__all__` and uncomment their contract lines in one commit; give `discover` and `listen_neighbors` a `Clock` and `active::scan` the Python's `progress`, with `--discover` unchanged.

## Boundaries & Constraints

**Always:** INV-3 (sockets only in namespaces, on 127.0.0.0/8), INV-7 (no `unsafe`, clippy `-D warnings`). `--discover` and `--active-scan` print, send and exit as before. The Python program behaves as before: an `__all__` changes no import (none uses `*`) and no E02 recording (none reads the eleven files). No new difference with the Python.

**Never:** create `airos-tui-flows` or its clippy root (story 3.8); searches in the interface, their progress on screen, `NO_IPV4` there (story 3.12); port any of the eleven modules (stories 3.3 to 3.6); touch the simulator, unit crates or recordings; call `stop_at_ctrl_c` anywhere new.

## I/O & Edge-Case Matrix

| ID | Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----|----------|--------------|---------------------------|----------------|
| E03-REQ-01, E03-REQ-02, E03-REQ-02.1 | Circle through a subfolder | Copy of `airos-tui-io`: `airos.rs` moved to `airos/mod.rs`, which names `login::…`; `airos/login.rs` takes `super::AirOS` | `a circle: airos -> airos/login -> airos` (`a_circle_through_a_subfolder_is_found`) | `super::` past the root, or a second file of one module: error naming it |
| E03-REQ-01.1 | Long file | Copy with `airos/read.rs` of 601 lines; another of 600 | Names `airos/read.rs: 601 lines`; passes (`a_long_file_is_found`) | — |
| E03-REQ-01.2, E03-REQ-04 | Today's workspace | No `airos-tui-flows`; simulator files over 600 lines | Passes (`no_crate_has_a_circle_and_no_comment_names_a_line`) | — |
| E03-REQ-02.2 | Binary with modules | Copy of `airos-tui` with `mod x;` in `bin/` or `main.rs` | Error, as today (`a_binary_with_modules_is_refused`) | — |
| E03-REQ-03 | Long functions | Each root (`lib.rs`, `main.rs`, `bin/*.rs`) of the ordered crates | Has `#![deny(clippy::too_many_lines)]` (`the_ordered_crates_deny_long_functions`); clippy passes | — |
| E03-REQ-06 | Client in `ui/` | Copies of `airos-tui` with `ui/theme.rs` using `airos_tui_io::airos`, `airos_tui_io::{clock::Stop, http::Request}`, `DeviceLimits` | Each: `ui/theme uses …`; a comment, a string, `airos_tui_io::clock` or a module outside `ui/` pass (`the_interface_uses_no_client`) | — |
| E03-REQ-14.1 | Ctrl+C | Every module of the workspace | Only `airos-tui`'s `discover` and `interrupt` name `stop_at_ctrl_c` (`only_the_command_line_stops_at_ctrl_c`) | — |
| E03-REQ-10, E03-REQ-11 | `__all__` | `python3 tests/test_layers.py` | 18 modules checked; a module with an `__all__` that no contract lists fails, named | — |
| E03-REQ-12, E03-REQ-12.1 | Clock | `discover` and `listen_neighbors`, 600 s, a test clock moved to 600 | Each ends; fails if not within 60 real s (`each_search_ends_by_its_clock`) | — |
| E03-REQ-13, E03-REQ-13.1 | Progress | Active search of 127.0.0.2 to .5, `.4` and `.5` never answer | `(0,4,false)`, `(1,4,false)` … `(4,4,false)`, `(0,2,true)`, `(1,2,true)`, `(2,2,true)` (`it_tells_its_progress_as_the_pythons`) | — |
| E03-REQ-14 | Own Stop | Two searches, one after the other, each with its own `Stop` | First ends on its `Stop`; second still runs after, ends on its own (`each_search_ends_on_its_own_stop`) | — |
| INV-3 | No change | `compare_programs.py`, `compare_journals.py`, both netns suites; `compare_random.py` against the binary of before | Exit 0 | — |

</frozen-after-approval>

## Code Map

- `rust/airos-tui/tests/modules.rs` -- `modules()` (l. 55) refuses subfolders; `imports()`/`imported_by()` (l. 99–194) read only first names, `super::` as the root. Keep `tokens`, `circle`, `problems`, `python_lines`, `named`, `Copy::planted` (cached graph) and every existing case.
- `rust/airos-tui/tests/common/mod.rs` -- `files()` already recurses (read).
- `tests/test_layers.py` -- reads every contract's `^ +(core|device)/x.py: [...]` (l. 100–105); `misnamed()` (l. 112). Add the reverse check.
- `airos_tui/device/{templates,graphs,firmware,system,wireless,netmode,airview,tools,services,status,stations}.py` -- no `__all__`, no `import *` anywhere (grep). Copy `limits.py`'s form (comment + `__all__`, l. 15–19), right after the imports.
- `contract.yaml` l. 226–236 -- the eleven `# device/…` lines.
- `rust/RULES.md` l. 6 -- "Product crates"; spine l. 179 and l. 325 have the wording.
- `rust/crates/airos-tui-io/src/discovery.rs:38`, `neighbors.rs:82` -- `SystemClock.monotonic()` inside.
- `rust/crates/airos-tui-io/src/active.rs:92` (`scan`), `:107` (`round`); the second round runs even when empty (no-op today). Python: `discovery.py:1122–1155`.
- `rust/airos-tui/src/lib.rs:82` -- `search(…, discovery::discover)`; `discover.rs:279`, `:287` -- the other two calls. Tests call `search` with 4-arg closures (`tests/cli.rs`): keep that signature.
- `rust/crates/airos-tui-io/tests/active.rs` -- `Fast`, `search`, `says`; `scan` called at l. 87, 307, 368, 434, 523.
- E02 recordings read none of the eleven files (`recorded-from.json`, checked).

## Tasks & Acceptance

**Execution:**
- [x] Apply `/tmp/opencode/e03s1/keep-loop2.patch` (`git apply`): the code of loop 1, every task below; then change only `modules.rs`, as the next task says (Plan Change Log, loop 2).
- [x] `rust/airos-tui/tests/modules.rs` -- sources in memory by path; modules by path (`mod.rs` = folder); paths expanded (groups; `as` only in a `use`) and resolved to the deepest module, `crate`/`self`/`super`/relative-to-a-child/bound by a `use` (Design Notes); refuse `*` of a module with children but itself, and read a `self` as the binding it is; AD-47 checks for `ORDERED`, the roots' `deny` read from their leading inner attributes; the new tests of the matrix -- E03-REQ-01 to 06, 14.1.
- [x] `rust/RULES.md` -- amend "Product crates" (AD-47, simulator's E01 rules); add "Helpers of Python" (AD-48: four places in order, `fmt_g`, `[[size]]` stop, CPython test).
- [x] eleven `device/*.py` + `contract.yaml` + `tests/test_layers.py` -- `__all__` (isort-style order, as `ruff`'s RUF022), `#` off, reverse check with its self-check; one commit.
- [x] `discovery.rs`, `neighbors.rs` -- `clock: &dyn Clock` last parameter; `lib.rs`, `discover.rs` pass `&SystemClock`.
- [x] `active.rs` -- `scan(search, addresses, progress: impl FnMut(usize, usize, bool))`; `round` calls it at its start and after each address; second round only when some are left and not stopped; `discover.rs` passes a no-op; existing tests a no-op.
- [x] `rust/crates/airos-tui-io/tests/searches.rs` (new), `tests/active.rs` -- the clock, own-stop and progress tests.

**Acceptance Criteria:**
- E03-REQ-05: IF a file of `src/` passes 600 lines, THEN it is divided by what it does in this story.
- E03-REQ-05.1, E03-REQ-07 to E03-REQ-09: WHEN `rust/RULES.md` is read, it states AD-47's and AD-48's rules (review).
- E03-REQ-11.1: The commit that adds the eleven `__all__` takes the `#` off the eleven lines.

## Implementation Notes

- `modules.rs` reads each crate's `src/` into `Sources` (path → text). `modules()` maps them to modules by path, refuses a binary's `mod x;` and two files of one module, and `written()` with `expand()` gives every path, its groups and `as` expanded. `resolved()` takes it to the deepest module. The `self` rule and the rule for a path relative to a child apply at any depth of inline modules, as the root's rule did before. `wrong()` adds `unordered()` (600 lines; `client_in()` for `ui/` and the `ui` module itself) for `ORDERED`. `Copy::with` replaces or removes whole files and checks the copy as a crate of the program; `Copy::planted` is unchanged.
- `ui/`'s messages are `ui/theme uses airos_tui_io::airos`, `…::http`, `…::*`, `…::self`, `airos_tui_io whole` (the crate alone or renamed) and `DeviceLimits`.
- `the_ordered_crates_deny_long_functions` asserts that the four known roots are among those found, not that they are equal, so story 8's crate adds its own with no change. Every root already had the `deny`.
- The eleven `__all__` use limits.py's comment as it is, and RUF022's order (`_BRIDGE_EBTABLES` and `_DMZ_SERVICES` sort as constants). templates.py's fits on one line. `test_layers.py`: `unlisted()`, checked as "no module but those 18 has an __all__", with its self-check on the copy of config.py.
- `searches.rs`: a `Held` clock (reads and sleeps counted; a sleep lasts until its stop) and `Running`, whose waits time out at 60 s and then set the stop. Mutation check: with `discover` on `SystemClock` again, `each_search_ends_by_its_clock` fails at 60 s ("its clock is at … reads: 0 … after 60s"). It is restored.
- `it_tells_its_progress_as_the_pythons` also runs the Python's `active_scan` with `progress`, its `scan_addresses` replaced, on the same webs at the same time, and compares both with the matrix's list. The silent ports listen with backlog 0 (rustix, already a dependency of `airos-tui-io`) plus a filler connection.
- `uvx --offline ruff check` from the root fails at the baseline too: 62 findings, all in `rust/units/*/python/`, `rust/units/*/domain.py`, `tests/compare_*.py`, `tests/test_networks_netns.py` and `rust/crates/airos-tui-sim/tests/golden/capture.py`, from ruff 0.17.8. There are as many before and after this change. `ruff check airos_tui tests/test_layers.py` passes.
- Orchestrator, on reading the diff: `self::` inside an inline module named the file's module, where the code of before read it only outside them (the inline module's own items). `resolved()` gives none for it again, with a case in `a_circle_through_a_subfolder_is_found` that fails without the fix (checked). Re-ran fmt, `modules`, `searches`/`active`/`discovery`, clippy and `test_layers.py`: all pass.
- Loop 1: `written()` keeps each path's `as` name and whether a `use` takes it. `reached()` gives, from each module where a path starts, the deepest it goes through and the word after; a first word that `bound()` has starts at its modules, and outside a `use` the last word is not walked into. `bound()` reads every `use` of the file to a fixpoint (a `use` may start with a name that another binds), a name to a set of modules. `resolved()` keeps loop 0's refusals and messages. `denies_long_functions` reads only the leading `#![…]`, each to its closing `]`, and errs on one with no end. New test `a_circle_through_a_bound_module_is_found` (in `active`, paths into `airos/`, whose `login` takes `active`'s); new deny cases. Mutation checks, each caught by its cases: no binding, one pass only, `as` ignored, last word walked, any `#![deny]` anywhere, and the orchestrator's `self` fix removed. Only `modules.rs` differs from the patch (`git apply -R --check --exclude` on the other 22 files passes); the rebuilt `airos-tui` has loop 0's sha256.
- Not handled (Design Notes, "`pub(in …)`"): a visibility `pub(in crate::x)` is read as a path outside a `use`, so it gives an edge to `x`'s parent, a false circle at worst; `pub(in super::super)` fails as `super: not read`. Both loud, never a missed edge: checked in loop 2 with a throwaway test (`pub(in crate::airos)` → `lib`, `pub(in crate::airos::login)` → `airos`, `pub(in super::super)` in `airos/login` → `airos/login: super: not read`; `pub(in crate)` and `pub(super)` → nothing). No crate writes one today (`grep -rn "pub(in"`: none).
- Loop 2: `expand()` takes `in_use`; outside a `use` it leaves `as` unread, so the path ends before it and `written()` reads what follows as a path of its own. A group passes `in_use` on; `client_in()` reads as in a `use` (`true`), since it reads only words and starts at each `airos_tui_io` of its own. `resolved()` refuses only a `*` of another module with modules of its own; `self` is bound by `bound()`, as loop 1 had it. Cases: `{self, AirOS}` and `{self as a}` walked into `airos/login`, the cast and the qualified path's trait (`a_circle_through_a_bound_module_is_found`); `{self as up}; up::read::status()` replaces the pin of `self of airos: not read` (`a_circle_through_a_subfolder_is_found`). `use crate::{self as root};` in the simulator's copy was refused too (`is_err`, `self of lib`): it moved to the no-problem list, and `…; root::tools::f()` to the circle list (`each_fault_planted_in_a_copy_is_found`). Mutation checks, each caught: `as` outside a `use` an alias again (the cast and, on its own, the qualified path), `self` refused again (all three tests), and loop 1's six (no binding, one pass only, `as` ignored in a `use`, last word walked, any `#![deny]` anywhere, the orchestrator's `self::` fix removed). Only `modules.rs` differs from the patch (`git apply -R --check --exclude` on the other 22 files passes); the rebuilt `airos-tui` has sha256 `12543d6d…`.
- Pushed to `rust-port` on 2026-12-20, with the maintainer's yes: `d0dc246`, and `0b75044` (the `RULES.md` line of pass 1's deferral, with the maintainer's yes). CI's run 50717244282 is green in its five jobs, with Python 3.10 among them, and the release's run 50717244318 builds and proves both targets, with no draft.

## Plan Change Log

- **Loop 1 (2026-12-20), from the quick review's findings 1a, 1b and 3.** Triggered by: `modules.rs` missed the edge of a module bound by a `use` and walked into (`use crate::airos; airos::login::g()`), so a circle through a subfolder could pass (E03-REQ-01); it took an item named as a module for that module; and it took an inline module's `#![deny(…)]` for the root's. Amended: Design Notes ("A module bound by a `use`", "The last word of a path outside a `use`", "The roots' `deny`") and the `modules.rs` task. Known-bad state avoided: a structural test that names a module as checked while a circle through it passes. KEEP: everything of loop 0, as `/tmp/opencode/e03s1/keep-loop1.patch` holds it (23 files, `git apply --check` clean on the baseline): the eleven `__all__`, `contract.yaml`, `test_layers.py`, `RULES.md`, the `Clock`s, `progress`, `searches.rs`, `active.rs`'s test, and in `modules.rs` all but `resolved()`/`written()`/`denies_long_functions` and their tests; the orchestrator's fix for `self::` inside an inline module stays. Every case of loop 0 keeps passing; each new rule gets planted cases that fail without it. The binary of loop 0 (`rust/target/debug/airos-tui`, sha256 in `/tmp/opencode/e03s1/binaries.sha256`) passed every comparison: with `src/` as the patch has it, the rebuilt binary must have the same sha256.
- **Loop 2 (2026-12-20), from pass 2's findings 1 and 2a.** Triggered by: `expand()` took `X` of `path as X` as an alias outside a `use` too, so a path after a cast or a qualified path's `as` lost its edge (E03-REQ-01); and `resolved()` kept refusing `self` of a module with children, which loop 1's `bound()` already reads, so the crates' own `use crate::http::{self, …}` would fail once `http` is a folder. Amended: the `modules.rs` task, Design Notes ("`as` names a path only in a `use`", "A `self` is bound, not refused", "`pub(in …)`"). Known-bad state avoided: a structural test that misses an edge after `as`, and one that refuses an import style that hides nothing. KEEP: everything of loop 1, as `/tmp/opencode/e03s1/keep-loop2.patch` holds it (23 files, `git apply --check` clean on the baseline; loop 1's `modules.rs` is also at `/tmp/opencode/e03s1/modules-loop1.rs`): every other file unchanged; in `modules.rs`, `bound()`, `reached()`, the last word outside a `use`, the leading `#![…]`, the orchestrator's `self::` fix, and every case but the one that pins `self of airos: not read` (it becomes a case where `{self, …}` gives its edges). Each new rule gets planted cases that fail without it; loop 1's mutation checks still hold. `src/` stays as the patch has it, so `airos-tui` keeps sha256 `12543d6d…` (`/tmp/opencode/e03s1/binaries.sha256`).

## Review Triage Log

**Pass 1 (quick), 2026-12-20:** 1 medium, 4 low (one rejected), 2 false. Route: bad_plan (loopback 1); 5 deferred.

| # | Finding | Verdict | Route | Evidence |
|---|---------|---------|-------|----------|
| 1a | A module bound by `use` (`use crate::airos;`, or `as a`) and then walked into (`airos::login::g()`) gives no edge to `airos/login`: a circle through it is missed (E03-REQ-01) | medium | bad_plan | `resolved()` reads a bare first word only as a child of the writing module (`[first, ..] if child(...)`), else `Ok(None)`; the house style is `use crate::exchange;` then `exchange::send` (`active.rs`), so with subfolders `use crate::ui; ui::theme::X` is likely. The plan's design did not say how a `use` binds a module |
| 1b | Outside a `use`, a path's last word is taken as a module: `crate::airos::login()` (a `fn login` beside `mod login`) goes to `airos/login` | low | bad_plan | `deepest()` descends into every word that names a module; in an expression or a type the last word is an item, never a module. Same redesign as 1a |
| 3 | `denies_long_functions` takes a `#![deny(clippy::too_many_lines)]` anywhere, an inline module's too | low | bad_plan | It scans every 5-token window; Rust's crate-level inner attributes are the file's leading ones. A direct correction, folded into the amended plan |
| 5 | `RULES.md` "What gate does not see" does not say that a contract's module has its `__all__` before its unit, and that no other has one (`unlisted()`) | low | defer | True: the text stays correct but incomplete. Its fix edits an agent-context file |
| 2 | `ui/` could take the client through another module's re-export (`pub use airos_tui_io::airos::AirOS`) | low, rejected | — | Real but needs a deliberate re-export outside `ui/`; AD-47 names the paths, and the fix needs a transitive analysis |
| 4 | Verification lacks the golden capture, `compare_sims.py` and `compare_random.py` Python against Rust | false | — | No code defect. The first two ran and passed (103 cases; no difference); the third runs before closing |
| 6 | The wiki describes `modules.rs` of before | false | — | No code defect; the wiki is updated when closing, as AGENTS.md says |

**Pass 2 (quick, after loop 1), 2026-12-20:** 2 low, 1 low rejected, 1 false, 1 carried. Route: bad_plan (loopback 2).

| # | Finding | Verdict | Route | Evidence |
|---|---------|---------|-------|----------|
| 1 | Outside a `use`, `expand()` takes `X` in `path as X` as an alias and moves past it: when `X` starts a path (`crate::N as crate::airos::login::Size`, `<crate::A as crate::airos::login::Reader>::read()`), that path's edge is lost and a circle through it passes (E03-REQ-01) | low | bad_plan | Traced: `expand` returns `[crate, N]` with alias `crate` and stops at the next `::`; `written()` then skips each word after a `::` as the middle of a path. The form exists: `neighbors.rs:66`, `libc::PACKET_MR_MULTICAST as libc::c_ushort` (another crate's, so harmless there). The baseline's `imports()` read each `crate` on its own: new with this change. The plan said "paths expanded (groups, `as`)" without restricting the alias to a `use` |
| 2a | `resolved()` still refuses `self` of a module with children, though `bound()` (loop 1) binds `…::{self}` to the module's name and `{self as x}` to `x`, so a `self` hides no path; it refuses the crates' own style once such a module becomes a folder | low | bad_plan | `use crate::http::{self, …}` is in `exchange.rs:7`, `active.rs:31`, `airos.rs:16` (and `debug::{self, …}` in `exchange.rs:6`); `http.rs` has 495 lines, the longest, and AD-47 divides a file at 600 in the story that reaches it. The case at `modules.rs:818` pins the refusal. The plan's task and loop 1's KEEP ("`resolved()` keeps loop 0's refusals") ordered it |
| 2b | `use super::*;` in any file of a subfolder is refused, as its parent always has a child | low, rejected | — | Real, and by design: a `*` of a module with modules brings their names in unbound, so a path through them would be missed. Inline `mod tests { use super::*; }` stays allowed; modeling globs is more than a direct correction |
| 3 | `pub(in super::super)` makes the test fail (`super: not read`), where the Implementation Notes say `pub(in …)` gives "a false circle at worst" | false | — | A loud failure on a form no crate writes (`grep -rn "pub(in"`: none). The note's inaccuracy is corrected in loop 2 |
| 4 | `RULES.md` "What gate does not see" lacks the `__all__` rule that `unlisted()` checks; the deferral's reason does not hold, as this change already edits `RULES.md` | low | defer | carried — same location and claim as pass 1's row 5; the text still reads as that row describes |

**Pass 3 (quick, after loop 2), 2026-12-20:** 1 low rejected. No loopback, patch or deferral: the review ends.

| # | Finding | Verdict | Route | Evidence |
|---|---------|---------|-------|----------|
| 1 | A `ui/` module can reach `airos_tui_io::airos` or `::http` through a private `use` of `airos-tui`'s root (`use crate::airos::AirOS;` after `lib.rs`'s `use airos_tui_io::airos;`), which a private import makes visible to every descendant; `client_in()` reads only paths that start at `airos_tui_io` in `ui/` (E03-REQ-06) | low, rejected | — | Real in Rust, but it needs the root to import `airos` or `http`: `lib.rs` imports neither today (`clock`, `data`, `discovery`, `error`, `found`, `panic`), and the design puts the client behind `airos-tui-flows` (Session, connecting; arch l. 131, 224). The fix reads the root's imports of the client and checks `ui/`'s paths into the root against them: a new analysis, not a direct correction. Not pass 1's row 2 (a `pub use` elsewhere): another route, verified on its own |

## Design Notes

- **Time in tests.** The ticket's "5 s, ends in less than 1 s" would make a test depend on an event within 1 s. Instead: 600 s, a test clock the test moves, a 60-s real deadline. With `SystemClock` inside, the test fails.
- **Silent addresses, fast.** A listener with backlog 0 and one filler connection drops the search's SYN: connect times out (1.5 s). Should the kernel queue it, the 8-s read makes it silent too: same result, slower.
- **`progress` is a parameter**, not a `Search` field: workers share `Search` through `Arc`; the Python calls `progress` from the calling thread, as `round` does.
- **`ui/` check** also refuses `airos_tui_io::*`, `::self` and the crate alone or renamed: they would hide the three names.
- Resolution example (module `airos/login`): `super::AirOS` → `airos`; `super::read::X` → `airos/read`; `crate::airos::tools::f` → `airos/tools`; `mod tests { use super::*; }` → itself.
- **A module bound by a `use`** (loop 1). A `use` path that ends at a module binds that module, in the whole file (a `use` has no order), to its last word, to its `as` name, or, for `…::{self}`, to the module's own name; `as _` binds nothing. A relative path whose first word is bound goes on from that module, as one that starts with a child does: in `active`, `use crate::airos; fn f() { airos::login::g() }` and `use crate::airos as a; … a::login::g()` give `airos` and `airos/login`. A binding inside an inline module counts for the whole file too: more edges, never fewer.
- **The last word of a path outside a `use`** names an item (a function, a type, a constant, a macro), never a module: `crate::airos::login()` beside a `mod login` gives `airos`. A `use` path may end at a module, so there its last word is walked into as before.
- **The roots' `deny`** is read from the file's leading inner attributes (`#![…]` before the first item, which Rust asks of crate attributes), not from an inline module's.
- **`as` names a path only in a `use`** (loop 2). Elsewhere it is a cast or a qualified path's trait, and the path ends before it; what follows `as` is read as any other path. In `active`, `fn f() { crate::N as crate::airos::login::Size }` and `<crate::A as crate::airos::login::Reader>::read()` give `airos/login`.
- **A `self` is bound, not refused** (loop 2). A `use` of `…::{self}` (or `{self as x}`) binds the module, as loop 1 says, so it hides no path: `use crate::airos::{self, AirOS}; … airos::login::g()` gives `airos` and `airos/login`, also when `airos` has modules of its own. This is the crates' own style (`use crate::http::{self, …}` in `exchange.rs`, `active.rs`, `airos.rs`), and `http.rs`, with 495 lines, may be the first to become a folder. Only a `*` of a module with modules of its own, but the writer's, is refused: it brings their names in unbound. The `ui/` check's refusal of `airos_tui_io::self` is another rule and stays.
- **`pub(in …)`** is not handled; no crate writes one. `pub(in crate::x)` reads as a path to `x`'s parent, and `pub(in super::super)` fails as `super: not read`: both loud, never a missed edge. The Implementation Notes say so.

## Verification

**How to run them:** never two `cargo` or two `rust-anything` at once; debug builds only; temporary files in `/tmp/opencode/e03s1/`, deleted at the end; zsh does not split variables into words (use arrays); `ruff` only as `uvx --offline ruff check`. No commit, push, `sudo` or `apt`. The implementer runs the first five; the orchestrator runs the long ones (from `cargo test --workspace` on), one at a time, only while `/sys/class/power_supply/axp22x-ac/online` is 1, editing nothing meanwhile. The binary of before is `/tmp/opencode/e03s1/airos-tui-before` (built at the baseline).

**Commands** (in `rust/` unless said):
- `cargo test -p airos-tui --test modules --locked` -- passes
- `cargo test -p airos-tui-io --test searches --test active --test discovery --locked` -- passes
- `cargo fmt --all --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` -- clean
- `python3 tests/test_layers.py`; `uvx --offline ruff check` -- pass (from the root)
- `cargo build -p airos-tui --locked` -- builds
- `cargo test --workspace --locked` -- passes
- then `AIROS_TUI_BIN=$PWD/rust/target/debug/airos-tui python3 tests/test_neighbors_netns.py` and `…/test_networks_netns.py`, `python3 tests/compare_programs.py`, `python3 tests/compare_journals.py` -- exit 0
- `python3 tests/compare_random.py --rust /tmp/opencode/e03s1/airos-tui-before --rust rust/target/debug/airos-tui` -- no difference
- `python3 -u tests/run.py --e2e` -- once at the end
