---
title: 'The interface talks to the session without waiting for the antenna'
type: feature
ticket: '10'
created: '2026-12-27'
status: done
baseline_revision: '704920cb964d26818abf764c49468a3e37e0b15d'
route: full
route_source: auto
risk: high
review: quick
review_source: pinned
lenses_ran: [quick, high-risk-adversarial, high-risk-edge-cases, high-risk-verification-gaps]
review_loop_iteration: 0
context: [_bmad-output/initiative-rust-port/tickets/epic-read-only-connection/tickets/story-the-interface-talks-to-the-session-without-waiting-for-the-a.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/arch-epic-read-only-connection.md, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/arch-epic-read-only-connection/contract.yaml, _bmad-output/initiative-rust-port/tickets/epic-read-only-connection/ux-epic-read-only-connection/EXPERIENCE.md, _bmad-output/initiative-rust-port/ux-system-rust-port/DESIGN.md, _bmad-output/initiative-rust-port/ux-system-rust-port/EXPERIENCE.md, rust/RULES.md, docs/design.md, airos_tui/cli.py, airos_tui/screens/app.py, rust/crates/airos-tui-flows/src/channel.rs, rust/crates/airos-tui-flows/src/asking.rs, rust/crates/airos-tui-flows/src/prompt.rs, rust/crates/airos-tui-flows/src/session.rs, rust/crates/airos-tui-flows/src/notices.rs, rust/crates/airos-tui-flows/tests/face/mod.rs, rust/crates/airos-tui-flows/tests/stage/mod.rs, rust/crates/airos-tui-io/src/panic.rs, rust/crates/airos-tui-io/src/recent.rs, rust/crates/airos-tui-io/tests/common/mod.rs, rust/airos-tui/src/cli.rs, rust/airos-tui/src/lib.rs, rust/airos-tui/src/interrupt.rs, rust/airos-tui/src/log.rs, rust/airos-tui/src/ui/mod.rs, rust/airos-tui/src/ui/terminal.rs, rust/airos-tui/src/ui/widget.rs, rust/airos-tui/src/ui/frame.rs, rust/airos-tui/src/ui/form.rs, rust/airos-tui/src/ui/field.rs, rust/airos-tui/src/ui/valuebox.rs, rust/airos-tui/src/ui/list.rs, rust/airos-tui/src/ui/notice.rs, rust/airos-tui/src/ui/progress.rs, rust/airos-tui/tests/screens/mod.rs, rust/airos-tui/tests/terminal.rs]
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Traces:** E03-REQ-49, E03-REQ-53, E03-REQ-84, E03-REQ-85, E03-REQ-86, E03-REQ-87, E03-REQ-88, E03-REQ-89, E03-REQ-90, E03-REQ-91, E03-REQ-92, E03-REQ-93, E03-REQ-94, E03-REQ-95, E03-REQ-97, E03-REQ-98, E03-REQ-150; INV-1, INV-3, INV-4, INV-5, INV-7, INV-9; OKR-2, OKR-3

**Problem:** The widgets of story 2 and the flows of stories 8 and 9 exist, but nothing joins them: no thread runs the commands, no loop draws, and no question reaches the user.

**Approach:** The session's thread runs one numbered command at a time and gives its events. The main thread waits 50 ms at most for a key, takes the events, draws what changed, and answers each question. Panics, signals, a terminal that goes away and the interface's options end as C14 and C19 say. Story 11 opens it.

## Boundaries & Constraints

**Always:** INV-1 — `Disconnect` sends nothing; every request is one of the flows'. INV-3 — tests on 127.0.0.160 to 127.0.0.199, or in a namespace. INV-4 — made-up secrets only; a typed password in no file, standard error or `Debug`. INV-5 — `recent.json` as the Python writes it. INV-7 — no `unsafe`, clippy clean, no circle, no file of `src/` over 600 lines, no function over 100. INV-9 — every text through `tr()`. The ticket's clauses are the rules, and its Verification table has the exact inputs of each row below: each input is a case.

**Never:** a change in `airos_tui/`, `rust/units/` or `airos-tui-testing`; what `--discover`, `--active-scan` or `airos-tui` alone print, send or exit with; the requests, rates or events of the flows; opening the interface from the command line, the list before connecting, `AIROS_PASSWORD`, Esc in the panel and its question, Status, `--help`'s new options (3.11); the search before connecting (3.12); Stations (3.13); the station of Alignment (3.14); the tools' forms, what a new `Connect` takes, forgetting the speed test's credentials (3.15); a package that `rust/Cargo.lock` does not have; a difference with the Python beyond the ticket's four; a push without the maintainer's yes right before it.

## I/O & Edge-Case Matrix

"Loop": the interface's own, on a window and keys of the test, its commands run by a script. "Session": the real thread, on written answers or the Rust simulator. "Pty": a program of the tests in a pseudo-terminal.

| ID | Scenario | Expected Output / Behavior | Kept by (`rust/airos-tui/tests/` unless said) |
|----|----------|---------------------------|---------|
| E03-REQ-84 to 84.2 | Idle; a key, an event, a size, a second; 200 readings at once | no wait over 50 ms; one drawing for each change, none without | Loop, `app.rs` |
| E03-REQ-84.3, 87 | Esc and another section while a read takes 3 s | both drawn before its answer; that request whole; the next one after it | Session, `connected.rs` |
| E03-REQ-84.4, 84.6 | Keys typed before a box is drawn; Ctrl+C and a size among them | the keys do nothing; Ctrl+C leaves; the box in the new size | Loop, `app.rs` |
| E03-REQ-85 | The sources, and a planted copy | no `AirOS`, `http` nor `session`; the planted one refused | `modules.rs` |
| E03-REQ-86 to 86.5, 91.2 | The ticket's rows of 86 | in order, never mixed; one `Ended` each, last; nothing sent for one left before it starts; a `Connect` with no session ends the thread | `airos-tui-flows/tests/runner.rs` |
| E03-REQ-88, 88.1, 88.3, 88.7 | Left with a question, a progress, between readings; each end | closed at once; nothing drawn; a panic and a `Bug` alone are said; its `Snapshot` kept | Loop, `app.rs`; Session, `connected.rs` |
| E03-REQ-88.2, 93.3 | The password asked of a section left, or refused in one open | not asked; "Access denied" once | Session, `connected.rs` |
| E03-REQ-88.4 to 88.6, 49.19 | The survey, a ping and `Connect`, stopped | "Stopping…" with no Esc until the end; their results taken | Session, `connected.rs` |
| E03-REQ-49.2 to 49.12, 49.17, 49.21, 49.22, 49.24 | Each call and kind of field, at three sizes, in both languages | the ticket's rows of 49 | `asked.rs`, `boxes.rs` |
| E03-REQ-49, 49.13 to 49.16, 49.23, 53, 53.2 | The real `Prompt`: errors, warnings, Esc, the interface gone | the form as typed; the last values once; none, none, `Cancelled`, seen | `asked.rs` |
| E03-REQ-49.18 to 49.20, 49.25, 84.2 | A question closed by its flow; a progress behind another box | closed with no key; the same progress with its seconds | Loop, `app.rs` |
| E03-REQ-89 to 90.2, 90.4 | Disconnecting, and what waits for it | "Disconnecting…"; no request more; `recent.json` in the Python's order; one thread at a time | `runner.rs`; Session, `connected.rs` |
| E03-REQ-91, 91.1, 91.3, 93 to 93.2 | A command that panics, a thread that goes, a `Bug`, other errors | the ticket's notices, "-" if not written; the `Session` of before | `runner.rs`; Loop, `app.rs` |
| E03-REQ-91.4, 92, 92.1 | A panic at a key, an event, a drawing; twice | the notice over what it held; the second one: exit 1 and its text on standard error | Pty, `ends.rs` |
| E03-REQ-90.3, 94 to 94.4, 94.6, 95, 95.1, 97.5 | Each signal, a second one, an ignored one; no terminal; Ctrl+C anywhere | the ticket's codes; the terminal as it was | Pty, `ends.rs` |
| E03-REQ-94.5, must not change | The searches | no difference | the scripts of Verification |
| E03-REQ-97 to 97.4, 97.6, 98, 98.1 | The interface's options | as the Python's `args`, and its errors | `cli.rs`; `compare_programs.py`, `compare_random.py` |
| INV-4 | A password typed, with a panic, a `Bug`, a signal, `--debug` | nowhere | Pty, `ends.rs` |
| INV-9 | The texts | in Spanish: the Python's or the ticket's | `catalog.rs`; `asked.rs` |
| E03-REQ-84.5 | 60 s of the loop with Status, optimized, on the uConsole | CPU time and VmHWM in this plan | measured by hand |
| E03-REQ-150 | Differences | the ticket's four, and no other | review |

</frozen-after-approval>

## Code Map

Read on 2026-12-27 at `704920c`.

**Flows** (`rust/crates/airos-tui-flows/src/`)
- `channel.rs` -- `Order::new(number, command) -> (Order, Given)`; dropping a `Given` stops its command. `Reply` has a `Weak` to its place: the flow stopped waiting when `place.strong_count() == 0`; it has no accessor yet. Dropping a `Reply` that is still awaited sets the command's `Stop`. `Section::Stations`, `Tool::Search` and `End::Ended` have no flow: nothing builds them.
- `asking.rs` -- `Asking::new(number, stop, clock, &events)`. A stopped command's question gives none, also if it was answered. `fill` sends the same `Arc<Form>` each round; `Filled::Anyway` takes the last values.
- `session.rs`, `connect.rs`, `sections.rs`, `scans.rs`, `probes.rs`, `speed.rs`, `switch.rs` -- the flow of each command. `reading()` changes the `Session` and gives its `Snapshot` only at the end, so a panic leaves the one before (AD-53). `address(&device)` is what `recent.json` gets.
- `notices.rs` -- `failed(&Error, &DataDir) -> Notice` has already the three titles of E03-REQ-93.2, and writes the report of a `Bug`. It is private: make it public and use it, with no second copy.
- `tests/face`, `tests/stage` -- `Hands` (a clock that waits for nothing), `Log`, `Site`, `Antenna`; `airos-tui-io/tests/common` -- `Web`, `simulator`, `outside` (a namespace and a process for a test). Take them with `#[path]`, as the flows' tests do.

**Interface** (`rust/airos-tui/src/`)
- `ui/frame.rs` -- `Frame::key` gives a `Route`; with a box open Tab does nothing. `View` takes `&dyn Draw` for the content and the box. `ui/widget.rs` -- `Answer`, `Draw`, `Hint`.
- `ui/form.rs`, `ui/field.rs`, `ui/valuebox.rs` -- `Check` and `CheckAll` are `fn` pointers, a field is only a text or a password, an error is cut at the row's end, and `TextBox` has no label nor help. Only `tests/boxes.rs` and `tests/frame.rs` build them.
- `ui/notice.rs` -- `Confirmation`: a text as one color, `kind()` for the border. `ui/progress.rs` -- `seconds` is its caller's. `ui/scroll.rs` -- `Window::around`.
- `ui/text.rs` -- `paint` resets each cell, so a drawing after one that panicked half way starts clean.
- `ui/terminal.rs` -- `Screen::enter`, and the guard whose `Drop` leaves it. A signal's end drops nothing.
- `interrupt.rs` -- `stop_at_ctrl_c` is the searches' alone (AD-56); `is_ignored(signal)` serves here too. `log.rs` -- `close()` writes on standard error: after leaving the screen.
- `cli.rs` (403 lines) -- `Options.target` joins DEVICE and `--target`. `value()` already refuses an option as a value, as argparse. `lib.rs` -- `reported`, `guarded`; `answer` says E02-REQ-47's text.

**Others**
- `airos-tui-io/src/panic.rs` -- the hook drops whether it could write; `report_bug` gives it.
- crossterm 0.29, `event/source/unix/mio.rs` -- its read loop never ends at an error that is not `WouldBlock`: that is why its `poll` never returns once the terminal is gone. Its keys come from standard input if it is a terminal, else from `/dev/tty`.
- signal-hook 0.3.18 -- `flag::register_conditional_default(signal, flag)`: with the flag set, the signal's default action.
- rustix 1.1.6 is a dev-dependency of `airos-tui`, and in the binary through crossterm: its `event` feature brings no package.
- The Python, tried today: `-u=x` gives `x`, `-u==x` gives `=x`, `-uA=B` gives `A=B`, `-u -5` and `-u "-a b"` are values, the last `-u` wins, and its error says `argument -u/--user`. `--http --https` is an error at the second one, before a later `--help`, `--version` or unknown option. `--wait` takes `int()`'s texts (`+5`, `٣`), and one of more than 4,300 digits is "from 0 to 120 seconds".

## Tasks & Acceptance

**Execution:** each step ends with its tests passing.
- [x] (orchestrator) `/var/tmp/e03s10-build/airos-tui-before` -- the debug binary of the baseline -- "Must not change"
- [x] `airos-tui-io/src/panic.rs`, `tests/panic.rs` -- `written()`: whether the last report could be written -- E03-REQ-93.1
- [x] `airos-tui-flows/src/channel.rs`, `session.rs`, `notices.rs` -- out what has no flow; `Reply::waits`; `Session::remember(&DataDir)`; `failed` public, and `panicked` beside it -- E03-REQ-49.18, 89, 91.1, 93
- [x] `airos-tui-flows/src/runner.rs`, `lib.rs`, `tests/runner.rs` -- the session's thread -- E03-REQ-86 to 87, 89 to 89.4, 91
- [x] `airos-tui/src/ui/{field,form,valuebox,notice,progress}.rs`, `tests/{boxes,frame}.rs` -- the form on C17's `Form`, also as a value box; a list with its text; warnings; "Stopping…" -- E03-REQ-49.2 to 49.12, 49.17, 49.21 to 49.23
- [x] `airos-tui/src/ui/asked.rs`, `tests/asked.rs` -- each question with its `Reply` -- E03-REQ-49 to 49.25, 53
- [x] `airos-tui/src/app/{mod,section,link,state,run}.rs`, `Cargo.toml`, `tests/{app,connected}.rs`, `tests/stage/mod.rs` -- the interface and its loop -- E03-REQ-84 to 84.6, 88 to 88.7, 90 to 90.4, 91.1 to 93.3
- [x] `airos-tui/src/ui/terminal.rs`, `src/ends.rs`, `src/app/open.rs`, `tests/pty/mod.rs` (out of `terminal.rs`), `tests/ends.rs` -- the ends -- E03-REQ-90.3, 91.4 to 92.1, 94 to 95.1, 97.5
- [x] `airos-tui/src/cli.rs`, `discover.rs`, `lib.rs`, `tests/cli.rs`; `tests/compare_programs.py`, `tests/compare_random.py`, `tests/test_compare_random.py` if it names the options -- the options -- E03-REQ-97 to 98.1
- [x] `airos-tui/tests/modules.rs` -- no `AirOS`, `airos_tui_io::http` nor `airos_tui_flows::session` in `airos-tui`, with planted copies -- E03-REQ-85
- [x] `airos-tui-catalog/locales/es.json` -- "Disconnecting…" and the ticket's four texts, only in the Rust's -- INV-9
- [x] `docs/design.md` -- the ticket's four differences, and the map of the new modules -- E03-REQ-150
- [x] (orchestrator) in a scratch clone, one planted fault at a time: each rule of the channel, each question's answer, each signal and each end. Each one alone fails a test
- [x] (orchestrator) this plan's Implementation Notes -- the measure -- E03-REQ-84.5

**Acceptance Criteria:**
- E03-REQ-85: IF a request leaves for the antenna, THEN the session's thread or its command's helper shall have sent it.
- E03-REQ-84: WHILE a command runs, the main thread shall wait for nothing but a key, 50 ms at most, and its own terminal.
- E03-REQ-84.5 (OKR-2, OKR-3): WHEN the story ends, this plan shall hold the CPU time and the peak memory of 60 s of the loop.
- Must not change: WHEN the story ends, `git diff` shall show nothing in `airos_tui/`, `rust/units/` or `rust/crates/airos-tui-testing/`.

## Implementation Notes

**The interface's cost (E03-REQ-84.5).** Measured on the uConsole on 2026-12-28, on the charger and with nothing else running: the release profile, in a pseudo-terminal of 98×30, on the real session's thread against the Rust simulator in its own process on 127.0.0.160. Status's loop went on for 60 s, twice, a reading each second, drawn by a section of the tests:

| | First | Second |
|---|---|---|
| CPU time in those 60 s | 0.18 s, 0.3 % of one core | 0.16 s, 0.3 % |
| Most memory (`VmHWM`) | 4,700 kB | 4,696 kB |
| Written on the terminal | 8,218 bytes | 8,247 bytes |

With no session it held 3,832 kB. The real Status draws more than that section (stories 11 and 13); story 16 grades the OKR with `bench.py`.

**Two things are simpler than the Design Notes say,** found with the planted faults. The session's thread does not drop the session before its last `Ended`: it goes as the thread does, and the interface waits for that (`Got::Over`). And `leave_for_good` itself keeps the screen's turn for ever, in place of giving it to its caller; a drawing asks for no more than that turn.

## Plan Change Log

## Review Triage Log

Review of 2026-12-28: four lenses, 42 findings. Entries: P1 to P15, patches of the code; P16 to P22, tests that were missing; the rest rejected. No entry changes the plan.

| # | Lens | Finding | Verdict | Evidence | Route |
|---|---|---|---|---|---|
| 1 | adversarial | A form sent back loses what was typed if it comes in the turn of its answer | high | true: `settles` moves the form after the events, and `asks` takes only `self.form`, so `Asked::new` makes one anew (E03-REQ-49.13) | P1 |
| 2 | adversarial | A box under a notice takes keys pressed before it was seen | medium | true: `opened` is spent by the notice's drawing, and closing it does not set it again (E03-REQ-84.4) | P2 |
| 3 | adversarial | Ctrl+C from the help shows nothing | medium | true: `Frame::draw` returns after the help, and only `asks` and `says` close it (E03-REQ-89.1) | P3 |
| 4 | adversarial | A signal while the screen is entered leaves the terminal in the alternate one | medium | true: `enter` lets its turn go before it writes `EnterAlternateScreen`, with the signals already heard (E03-REQ-94.1) | P4 |
| 5 | adversarial | A signal between the flags and `Signals::new` is lost | medium | true: `ENDING` is set and nobody ends the program, which draws no more | P5 |
| 6 | adversarial | A section that panics at each tick piles up notices | medium | true, also at each reading: an hour of them is 3,600 boxes to close one by one | P6 |
| 7 | adversarial | A panic or a `Bug` of a command that is left to leave the program is never told | medium | true: its notice is queued and `goes_on` ends the loop in the same turn (E03-REQ-88.3, 91, 93) | P7 |
| 8 | adversarial | PgUp and PgDn go to the ends in a list with a text | low | true: `List` pages by its window, which there has every row. No flow gives such a list yet | P8 |
| 9 | adversarial | Forms and lists with a text do not say how much is left | low | true: `Tall` draws the mark alone (E03-REQ-78.12) | P9 |
| 10 | adversarial | Tab shows an empty panel with no session | medium | true: it hides the login's form in a small window, and the UX says that Connect has no panel | P10 |
| 11 | adversarial | The snapshot never reaches a section | low | true that no section gets it: what each one draws is stories 11 to 15's. The comment says the opposite | P11 |
| 12 | adversarial | The start section is not told that a `Connect` failed | low | true: what the list before connecting does with it is out of this story by its intent (3.11) | reject |
| 13 | adversarial | A switch that was stopped still changes the antenna | medium | true: only `!left` is asked, and its `Switch` may be on its way (as E03-REQ-90.4) | P12 |
| 14 | edge cases | As 1 | high | as 1 | P1 |
| 15 | edge cases | As 2, and a progress that opens behind the help | medium | as 2 and 3 | P2, P3 |
| 16 | edge cases | In a small window, with the focus in the panel, the keys row and the letters are the form's | medium | true: `hints` and `typing` look at the question and not at the focus (E03-REQ-78.22) | P13 |
| 17 | edge cases | As 10 | medium | as 10 | P10 |
| 18 | edge cases | As 4 | medium | as 4 | P4 |
| 19 | edge cases | As 13 | medium | as 13 | P12 |
| 20 | edge cases | As 6 | medium | as 6 | P6 |
| 21 | edge cases | A problem that names no field is out of sight in a form that scrolls | low | true with Enter in the last field: what is in sight follows the field alone. No flow gives one yet | P14 |
| 22 | edge cases | As 8, and the scroll mark over the last column of the widest row | low | true: the list is drawn as wide as when nothing scrolls | P8 |
| 23 | verification gaps | No test says that a normal end of the thread has no notice | medium | as filed | P16 |
| 24 | verification gaps | No test asks for a second thing while a first one waits for the session's end | medium | as filed | P17 |
| 25 | verification gaps | No test presses a key once a session ended with the focus in the panel | medium | as filed | P18 |
| 26 | verification gaps | No test has a notice that comes with the help open | medium | as filed | P19 |
| 27 | verification gaps | No test has two notices | medium | as filed | P20 |
| 28 | verification gaps | No test looks at the panel under a box | low | as filed | P21 |
| 29 | verification gaps | No test has a title longer than its border | medium | as filed: the login's has the host | P22 |
| 30 | verification gaps | As 3, and a progress behind the help | medium | as 3 | P3 |
| 31 | verification gaps | As 4 | medium | as 4 | P4 |
| 32 | quick | As 1 | high | as 1 | P1 |
| 33 | quick | As 4 | medium | as 4 | P4 |
| 34 | quick | Keys that change nothing draw | low | true of Tab over a box, of a key that the help ignores, of a small window, and of ↑↓ at the panel's ends: a drawing with no difference writes nothing on the terminal. The panel's is one line; the others take a new route of `Frame::key` | P15, the panel's alone |
| 35 | quick | As 2 | medium | as 2 | P2 |
| 36 | quick | As 16 | medium | as 16 | P13 |
| 37 | quick | As 10 | medium | as 10 | P10 |
| 38 | quick | As 8 | low | as 8 | P8 |
| 39 | quick | This plan has no measure | false | the orchestrator's task, after the review; no defect in the code | reject |
| 40 | quick | This plan has no planted faults | false | as 39 | reject |
| 41 | quick | Two copies of how an antenna is remembered | false | the one helper is `remember_device`: `connected` calls it before there is a `Session` | reject |
| 42 | quick | As 6 | medium | as 6 | P6 |
| 43 | planted faults | Nine faults failed no test: a command left before it starts runs; the question of a stopped command takes the focus; a connection asked for as the user leaves takes the place of leaving; a progress that says more drops the keys pressed; the help stays over "Disconnecting…", as another antenna is on its way or as Ctrl+C is pressed over it; a form's focus goes to its last error; once a signal ends the program, somebody enters the screen again, or a drawing waits | medium | true: each one passed the test files that should see it. The code is right in all nine | P23, tests |
| 44 | planted faults | The session dropped by hand as its thread ends changes nothing | low | true: the thread ends in that same turn | P24, out |
| 45 | planted faults | A test of `prompt.rs` hangs, in place of failing, if a question that is dropped does not cancel | low | true: its decision had no limit | P25 |

P4 and P5 have no test of their own: no test can choose the instant between two system calls where each one mattered.

**The planted faults** (2026-12-28, one at a time in a scratch clone, each against the test files that should see it): 172, of each rule of the channel, each question's answer, each signal and each end. Each one fails a test, the nine of row 43 after P23.

After the patches, all of Verification passed on 2026-12-28: 482 Rust tests, no difference in any comparison, with the Python or with the binary of before, and the battery with 2,806 OK, none failed and none skipped.

Pushed to `rust-port` on 2026-12-28, with the maintainer's yes: `9006768`. CI's run 52344698739 is green in its five jobs, x86-64 and ARM, and the release's run 52344698596 builds and proves both targets, with no draft, as there was no tag.

## Design Notes

- **The session's thread lives in `airos-tui-flows`,** as `runner`: only that crate's flows name `Session`, and E03-REQ-85's test then needs no exception. It takes what runs a command, so a test gives its own:

  ```rust
  pub struct Running { pub orders: Sender<Order>, pub events: Receiver<Event> }
  pub fn start(data: DataDir, clock: Arc<dyn Clock>) -> io::Result<Running>;
  pub fn start_with(clock: Arc<dyn Clock>, runs: impl FnMut(Command, &mut Option<Session>, &Asking<'_>) -> End + Send + 'static) -> io::Result<Running>;
  ```

  For each order: left before it starts, its `Ended` and nothing else (`Disconnect` always runs); else `runs` under `catch_unwind`, a panic being `End::Panicked`. After `Disconnect`, or a `Connect` that does not end with `Stay`, it drops the session, gives that `Ended` and returns.
- **What has no flow leaves the enums** (`Stations`, `Search`, `End::Ended`): each comes back with its flow, and the compiler then finds every `match` that lacks it (INV-7).
- **One form.** `ui::form::Form` holds C17's `Arc<Form>` and what was typed: its checks are `Field::problem` and `applies`, so no rule is written twice. With one field it draws itself as the value box, and `TextBox` goes. It lays itself out as a list of lines (heading, text, label and value, error or reason, problems with no field, buttons, help), so a long text wraps and scrolls with the focus; ↑ in the first field scrolls up to what is above. `tests/boxes.rs` keeps its checks of story 2, on the new constructors.
- **`ui::asked::Asked`** is one open question: its widget and its `Reply`, in an `Option` taken only when it is answered, so that a panic at a key does not lose it. The form of the last round stays until its command ends: another `Fill` with the same `Arc` shows it again. A `Fill` whose problems are all warnings opens "Attention" over it, on the same `Reply`.
- **`app` holds the interface,** in modules that import only from those before: `section` (the trait that a section implements: `Draw`, a key to an `Act`, an event, its hints, its help, the seconds that it shows), `link` (the commands sent and not ended, each live, stopped or left, and what each event means now), `state` (the window, the question, the progress, the notices, and what waits for the end), `run` (the loop), `open`.
- **The order of a turn** is a key, then every event, then a drawing. A key pressed in the same wait as a question goes to what was in sight. After the first drawing of a box that opened by itself, the loop reads the keys that are waiting and drops them, but for Ctrl+C and a size.
- **What is over what:** a notice of a panic or an error, then the question, then "Stopping…" or "Disconnecting…", then the command's progress. Any stopped command shows "Stopping…" until its `Ended`, also a ping, which had no progress (E03-REQ-88.5 and its row). A form of several fields stands in the content's place, where Tab goes on hiding the panel; the other questions are boxes, where it does nothing.
- **What waits for an end** is one thing to do next (`connect`, a search, leave): a later one takes its place, and leaving is never replaced. `Switch`'s `Connect` comes from a function that the owner gives, as what it takes is stories 11 and 15's.
- **Panics of the interface:** each key, each event and each drawing runs under `catch_unwind`. The first one puts its notice on top; `panicked` is cleared only by a drawing that ends well, and a second one with it set ends the loop with 1.
- **The ends** (`ends.rs`): a thread hears the signals that are not ignored, and another waits on the terminal for its hang-up alone (`poll` with no events, no CPU). Both end through one function: it sets `ENDING`, takes the screen's lock, leaves the screen, closes the log and exits. `Screen::draw` takes that lock and, with `ENDING` set, never draws again. The hang-up waits 1 s first, so that a SIGHUP on its way gives its 129. `register_conditional_default` with `ENDING`, for SIGHUP and SIGTERM, ends the program at a second one, also with the first blocked on its output.
- **`Options`** has DEVICE and `--target` apart, and gives the search's place from both, so `discover.rs` changes in one line.

## Verification

Never two `cargo` at once; debug builds only, but for the measure; each test run under `timeout`; temporary files in `/var/tmp/e03s10-build/`, deleted at the end. The implementer runs the first four; the orchestrator the rest, one at a time, on the charger, with the free space looked at before, and editing nothing meanwhile. No commit, push, `sudo` or `apt`.

**Commands** (in `rust/` unless said):
- `cargo test -p airos-tui-io --test panic --locked`; `cargo test -p airos-tui-flows --locked` -- passes
- `cargo test -p airos-tui --locked` -- passes
- `cargo fmt --all --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings` -- clean
- `cargo build -p airos-tui --locked` -- builds; `airos-tui --http --https` exits with 2
- `cargo test --workspace --locked` -- passes
- `python3 rust/crates/airos-tui-sim/tests/golden/capture.py --check`; `python3 tests/compare_sims.py` (from the root) -- exit 0
- with `AIROS_TUI_BIN=$PWD/rust/target/debug/airos-tui`: `python3 tests/test_neighbors_netns.py`, `tests/test_networks_netns.py`, `tests/compare_programs.py`, `tests/compare_journals.py`, `tests/compare_random.py` -- exit 0
- `python3 tests/compare_random.py --rust /var/tmp/e03s10-build/airos-tui-before --rust rust/target/debug/airos-tui --kind KIND`, for `web`, `udp` and `both` -- no difference (the lines of `cli` have the new options, which the old binary refuses)
- `python3 -u tests/run.py --e2e` -- passes, once at the end

**Manual checks:**
- The measure: the Rust simulator in its own process on 127.0.0.160; the loop with Status for 60 s in a pseudo-terminal of 98×30, in an optimized build of a scratch clone; its CPU time from `/proc/<pid>/stat` and its `VmHWM`, with the charger on and nothing else running.
- `docs/design.md` has the ticket's four differences, and no other of this story.
